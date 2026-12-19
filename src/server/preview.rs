//! Serve the original PDF, or a local, fixed-layout rendition of an Office file.
//! A cache entry never grants access. Each document and range request goes
//! through the same class and submission checks as the original attachment.
use super::*;
use axum::extract::{Path, Request};
use std::{
    fs,
    io::Read,
    path::Path as FsPath,
    process::{Command as Process, Stdio},
    time::Instant,
};
use tokio::sync::Semaphore;
use tower_http::services::ServeFile;

// A single worker bounds the memory cost for a local installation. Waiting
// requests check the cache again after obtaining the permit.
static OFFICE: Semaphore = Semaphore::const_new(1);
const INVALID: &str = "Dokumen tidak bisa dibuka. Pastikan berkas valid dan tidak terkunci sandi.";
const PROFILE: &str = include_str!("office-profile.xcu");

fn converter() -> PathBuf {
    if let Some(path) = std::env::var_os("LUMINA_SOFFICE").filter(|p| !p.is_empty()) {
        return path.into();
    }
    #[cfg(windows)]
    {
        for path in [
            PathBuf::from(".local/libreoffice/program/soffice.com"),
            PathBuf::from(std::env::var_os("ProgramFiles").unwrap_or_default())
                .join("LibreOffice/program/soffice.com"),
        ] {
            if path.is_file() {
                return path;
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let path = PathBuf::from("/Applications/LibreOffice.app/Contents/MacOS/soffice");
        if path.is_file() {
            return path;
        }
    }
    PathBuf::from("soffice")
}

#[derive(Default, Serialize)]
struct Info {
    start: usize,
    sheets: Vec<String>,
}

pub(super) async fn show(
    State(db): State<Database>,
    Path(key): Path<String>,
    request: Request,
) -> Result<Response> {
    let info = request.uri().query() == Some("info=1");
    let digest = cookie(request.headers());
    let check = digest.clone();
    let (file, start) = db
        .run(move |con| {
            let me = db::user(con, &check)?;
            let f = files::access(con, &key, &me, files::Access::Preview)?;
            ensure(
                f.office() || f.ext() == "pdf",
                "Format pratinjau tidak didukung.",
            )?;
            let start = if info {
                con.query_row(
                    "SELECT COALESCE(json_extract(preview,'$.start'),0) FROM files WHERE key=?",
                    [&key],
                    |r| r.get::<_, usize>(0),
                )?
            } else {
                0
            };
            Ok((f, start))
        })
        .await?;

    let mut metadata = Info {
        start,
        ..Default::default()
    };
    let path = if file.office() {
        let cache = db.root.join("previews").join(format!("{}.pdf", file.key));
        if !tokio::fs::try_exists(&cache).await? {
            let permit = tokio::time::timeout(Duration::from_secs(90), OFFICE.acquire())
                .await
                .map_err(|_| {
                    Problem(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "Antrean pratinjau sedang penuh. Coba lagi sebentar.".into(),
                    )
                })?
                .map_err(Problem::system)?;
            let original = db.file(&file.key);
            let target = cache.clone();
            let ext = file.ext();
            tokio::task::spawn_blocking(move || {
                let _permit = permit;
                if target.try_exists()? {
                    return Ok(());
                }
                convert(&original, &target, &ext)
            })
            .await
            .map_err(Problem::system)??;
            // Membership or publication may have changed during conversion.
            let key = file.key.clone();
            db.run(move |con| {
                let me = db::user(con, &digest)?;
                files::access(con, &key, &me, files::Access::Preview)
            })
            .await?;
        }
        if info && file.ext() == "xlsx" {
            if let Ok(bytes) = tokio::fs::read(cache.with_extension("json")).await {
                metadata.sheets = serde_json::from_slice(&bytes).unwrap_or_default();
            }
        }
        cache
    } else {
        db.file(&file.key)
    };
    if info {
        return Ok(Json(metadata).into_response());
    }
    let mut response = ServeFile::new(path)
        .try_call(request)
        .await?
        .into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/pdf"),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("inline"),
    );
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    Ok(response)
}

pub(super) fn forget(db: &Database, key: &str) -> Result<()> {
    for suffix in ["pdf", "json"] {
        let path = db.root.join("previews").join(format!("{key}.{suffix}"));
        if let Err(e) = fs::remove_file(path) {
            if e.kind() != std::io::ErrorKind::NotFound {
                return Err(e.into());
            }
        }
    }
    Ok(())
}

fn inspect_office(path: &FsPath, ext: &str) -> Result<Vec<String>> {
    let main = match ext {
        "docx" => "word/document.xml",
        "pptx" => "ppt/presentation.xml",
        "xlsx" => "xl/workbook.xml",
        "doc" | "ppt" | "xls" => return Ok(vec![]),
        _ => return Err(Problem::invalid(INVALID)),
    };
    let mut archive =
        zip::ZipArchive::new(fs::File::open(path)?).map_err(|_| Problem::invalid(INVALID))?;
    ensure(
        archive.len() <= 20_000
            && archive
                .decompressed_size()
                .is_some_and(|n| n <= 512 * 1024 * 1024),
        "Dokumen terlalu besar untuk dirender.",
    )?;
    let entry = archive
        .by_name(main)
        .map_err(|_| Problem::invalid(INVALID))?;
    if ext != "xlsx" || entry.size() > 4 * 1024 * 1024 {
        return Ok(vec![]);
    }
    let mut xml = String::new();
    entry
        .take(4 * 1024 * 1024)
        .read_to_string(&mut xml)
        .map_err(|_| Problem::invalid(INVALID))?;
    Ok(sheet_names(&xml))
}

// Calc's SinglePageSheets includes hidden sheets. Only use it for workbooks
// with all sheets explicitly accounted for and visible. Otherwise use Calc's
// normal print layout (also for binary .xls files).
fn sheet_names(xml: &str) -> Vec<String> {
    use quick_xml::{events::Event, Reader};
    let mut reader = Reader::from_str(xml);
    let mut names = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(e) | Event::Empty(e)) if e.local_name().as_ref() == b"sheet" => {
                let mut name = String::new();
                for attr in e.attributes() {
                    let Ok(attr) = attr else { return vec![] };
                    let Ok(value) = attr.decode_and_unescape_value(reader.decoder()) else {
                        return vec![];
                    };
                    match attr.key.local_name().as_ref() {
                        b"state" if value != "visible" => return vec![],
                        b"name" => name = value.to_string(),
                        _ => {}
                    }
                }
                if name.is_empty() || name.len() > 256 || names.len() >= 512 {
                    return vec![];
                }
                names.push(name);
            }
            Ok(Event::Eof) => return names,
            Err(_) | Ok(Event::DocType(_)) => return vec![],
            _ => {}
        }
    }
}

// The optional portable Windows installer pre-initializes a clean profile
// using only a bundled blank document. Never reuse a live conversion profile.
#[cfg(windows)]
fn copy_template(source: &FsPath, target: &FsPath) -> std::io::Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let dest = target.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_template(&entry.path(), &dest)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

fn convert(source: &FsPath, output: &FsPath, ext: &str) -> Result<()> {
    let sheets = inspect_office(source, ext)?;
    let filter = match ext {
        "doc" | "docx" => "pdf:writer_pdf_Export",
        "ppt" | "pptx" => "pdf:impress_pdf_Export",
        "xlsx" if !sheets.is_empty() => {
            r#"pdf:calc_pdf_Export:{"SinglePageSheets":{"type":"boolean","value":"true"}}"#
        }
        _ => "pdf:calc_pdf_Export",
    };
    let dir = std::path::absolute(output.parent().ok_or_else(Problem::missing)?)?;
    fs::create_dir_all(&dir)?;
    // Separate, short-lived profile, with no access to any open LibreOffice
    // session, preferences or trusted locations from the user's profile.
    let job = tempfile::Builder::new().prefix("office-").tempdir_in(dir)?;
    let profile = job.path().join("profile");
    let binary = converter();
    #[cfg(windows)]
    if binary == FsPath::new(".local/libreoffice/program/soffice.com") {
        let seed = FsPath::new(".local/office-template");
        if seed.join("ready").is_file() {
            copy_template(&seed.join("user"), &profile.join("user"))?;
        }
    }
    fs::create_dir_all(profile.join("user"))?;
    let settings = profile.join("user/registrymodifications.xcu");
    // Always enforce the current security preferences, even with a cached template.
    let config = fs::read_to_string(&settings).unwrap_or_default();
    let config = match (config.rfind("</oor:items>"), PROFILE.find("<item ")) {
        (Some(end), Some(start)) => format!("{}{}", &config[..end], &PROFILE[start..]),
        _ => PROFILE.to_owned(),
    };
    fs::write(settings, config)?;
    let url = url::Url::from_directory_path(&profile)
        .map_err(|_| Problem::system("Invalid profile path"))?;
    let input = job.path().join(format!("document.{ext}"));
    fs::copy(source, &input)?;
    let mut process = Process::new(binary);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        process.creation_flags(0x08000000);
    }
    let mut child = process.arg(format!("-env:UserInstallation={url}"))
        .args(["--headless", "--nologo", "--norestore", "--nodefault", "--nofirststartwizard", "--convert-to", filter, "--outdir"])
        .arg(job.path()).arg(&input)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Problem(StatusCode::SERVICE_UNAVAILABLE, "Pratinjau Office belum aktif di server. Hubungi pengelola untuk mengaktifkan LibreOffice.".into())
            } else { Problem::system(e) }
        })?;
    let start = Instant::now();
    let result = job.path().join("document.pdf");
    loop {
        if let Some(status) = child.try_wait()? {
            ensure(status.success() && result.is_file(), INVALID)?;
            break;
        }
        if start.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Problem(
                StatusCode::GATEWAY_TIMEOUT,
                "Pratinjau membutuhkan waktu terlalu lama. Coba lagi atau buka berkas asli.".into(),
            ));
        }
        std::thread::sleep(Duration::from_millis(75));
    }
    let mut signature = [0u8; 5];
    ensure(
        fs::File::open(&result)?.read_exact(&mut signature).is_ok() && &signature == b"%PDF-",
        INVALID,
    )?;
    if !sheets.is_empty() {
        fs::write(output.with_extension("json"), json(&sheets)?)?;
    }
    // Rename on the same volume so concurrent readers see only complete PDFs.
    fs::rename(result, output)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_visible_workbooks_get_sheet_tabs() {
        let names = sheet_names(
            r#"<sheets><sheet name="Nilai &amp; Umpan balik"/><sheet state="visible" name="Tugas"></sheet></sheets>"#,
        );
        assert_eq!(names, ["Nilai & Umpan balik", "Tugas"]);
        for state in ["hidden", "veryHidden"] {
            let xml =
                format!(r#"<sheets><sheet name="A"/><sheet name="B" state="{state}"/></sheets>"#);
            assert!(sheet_names(&xml).is_empty());
        }
        assert!(sheet_names("<sheets><sheet name='A'/><sheet/>").is_empty());
    }
}
