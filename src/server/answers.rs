//! Answer uploads stay in a private, per-upload directory until a local
//! antivirus reports success. File names and content never become commands.
use super::*;
use std::{
    fs::File,
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command as Process, Stdio},
    time::Instant,
};
use tokio::sync::Semaphore;

static SCANS: Semaphore = Semaphore::const_new(2);
const MAX_EXPANDED: u64 = 100 * 1024 * 1024;
const INVALID_ZIP: &str =
    "ZIP tidak dapat diperiksa. Gunakan arsip yang utuh, tanpa sandi atau tautan simbolis.";
pub(super) const TOO_LARGE: &str = "Setiap berkas jawaban maksimal 10 MB.";

pub(super) fn authorize(con: &Connection, me: &Person, class: Id, task: Id) -> Result<()> {
    allow(!me.teacher())?;
    let c = db::load(con, class, Some(me))?;
    allow(!c.archived)?;
    let task = c
        .task(task)
        .filter(|t| t.live() && t.assigned(me.id))
        .ok_or_else(Problem::missing)?;
    let work = task.work(me.id);
    ensure(
        !work.returned && (!work.handed_in() || task.edit),
        "Penyerahan sudah terkunci.",
    )?;
    ensure(
        !task.overdue(now()) || task.late || work.revision,
        "Tenggat penyerahan sudah lewat.",
    )
}

pub(super) fn record(con: &Connection, key: &str, digest: &str) -> Result<()> {
    con.execute(
        "INSERT OR REPLACE INTO answer_scans(file_key,digest,checked_at) VALUES(?,?,?)",
        params![key, digest, now()],
    )?;
    Ok(())
}

pub(super) fn check_receipts(
    con: &Connection,
    class: Id,
    student: Id,
    files: &[Attachment],
) -> Result<()> {
    for file in files.iter().filter(|f| f.url.is_empty()) {
        ensure(file.size <= MAX_ANSWER_BYTES, TOO_LARGE)?;
        ensure(con.exists(
            "SELECT 1 FROM files f JOIN answer_scans a ON a.file_key=f.key AND a.digest=f.digest
             WHERE f.key=? AND f.classroom=? AND f.owner=? AND f.size<=?",
            params![file.key, class, student, MAX_ANSWER_BYTES],
        )?, "Berkas belum diperiksa. Unggah kembali lewat Tambahkan atau buat.")?;
    }
    Ok(())
}

/// Re-check attachments already present in a draft from before answer scans
/// were introduced. Never accept a fresh generic upload via this route.
/// Do the I/O outside SQLite's write transaction. Submission rechecks receipts.
pub(super) async fn check_legacy(
    db: &Database,
    session: String,
    class: Id,
    task: Id,
    files: &[Attachment],
) -> Result<()> {
    ensure(files.len() <= 20, "Maksimal 20 lampiran.")?;
    let keys = files
        .iter()
        .filter(|f| f.url.is_empty())
        .map(|f| &f.key)
        .collect::<Vec<_>>();
    if keys.is_empty() {
        return Ok(());
    }
    let requested = json(&keys)?;
    let pending=db.run(move |con|{
        let me=db::user(con,&session)?;
        let mut stmt=con.prepare(
            "SELECT DISTINCT f.key, f.name, f.digest, f.size
             FROM files f JOIN work w ON w.classroom=f.classroom AND w.student=f.owner,
                  json_each(w.payload,'$.files') attachment
             WHERE f.key IN (SELECT value FROM json_each(?)) AND f.owner=? AND f.classroom=? AND w.task=?
               AND f.key=json_extract(attachment.value,'$.key')
               AND NOT EXISTS (SELECT 1 FROM answer_scans WHERE file_key=f.key AND digest=f.digest)"
        )?;
        let rows=stmt.query_map(params![requested,me.id,class,task],|r|Ok((
            r.get::<_,String>(0)?, r.get::<_,String>(1)?,r.get::<_,String>(2)?, r.get::<_,u64>(3)?
        )))?.collect::<rusqlite::Result<Vec<_>>>()?;
        if !rows.is_empty() { authorize(con,&me,class,task)?; }
        Ok(rows)
    }).await?;
    for (key, name, digest, size) in pending {
        ensure(size <= MAX_ANSWER_BYTES, TOO_LARGE)?;
        ensure(
            key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit()),
            "Berkas tidak valid.",
        )?;
        let dir = tempfile::Builder::new()
            .prefix(".scan-")
            .tempdir_in(db.root.as_ref())?;
        let copy = dir.path().join(format!("file.{}", suffix(&name)));
        let source = db.file(&key);
        ensure(
            tokio::fs::metadata(&source).await?.len() == size,
            "Ukuran berkas berubah. Unggah kembali berkas.",
        )?;
        tokio::fs::copy(&source, &copy).await?;
        scan(dir, copy, digest.clone()).await?;
        db.run(move |con| record(con, &key, &digest)).await?;
    }
    Ok(())
}

pub(super) fn suffix(name: &str) -> &str {
    name.rsplit_once('.')
        .map(|(_, ext)| ext)
        .filter(|s| !s.is_empty() && s.len() <= 16 && s.bytes().all(|b| b.is_ascii_alphanumeric()))
        .unwrap_or("bin")
}

#[derive(Default)]
struct ArchiveBudget {
    bytes: u64,
    entries: usize,
    listing: Vec<String>,
}

// The scanner checks the archive itself and each member. Work on generated
// flat paths, never materialize archive-controlled paths or follow symlinks.
fn unpack(path: &Path, dir: &Path, depth: u8, budget: &mut ArchiveBudget) -> Result<()> {
    ensure(
        depth <= 3,
        "ZIP bersarang terlalu dalam. Maksimal tiga tingkat.",
    )?;
    let mut zip =
        zip::ZipArchive::new(File::open(path)?).map_err(|_| Problem::invalid(INVALID_ZIP))?;
    ensure(
        budget.entries.saturating_add(zip.len()) <= 2000,
        "Maksimal 2.000 entri dalam ZIP.",
    )?;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|_| Problem::invalid(INVALID_ZIP))?;
        ensure(
            !entry.encrypted()
                && !entry.is_symlink()
                && entry.enclosed_name().is_some()
                && entry.name().len() <= 1024
                && !entry.name().chars().any(char::is_control),
            INVALID_ZIP,
        )?;
        budget.entries += 1;
        if entry.is_dir() {
            continue;
        }
        let size = entry.size();
        let remaining = MAX_EXPANDED - budget.bytes;
        const EXPANSION: &str = "Total isi ZIP setelah dibuka maksimal 100 MB.";
        ensure(size <= remaining, EXPANSION)?;
        let ext = suffix(entry.name()).to_ascii_lowercase();
        let child = dir.join(format!("item-{}.{}", budget.entries, ext));
        if depth == 1 {
            let meta = Attachment {
                size,
                ..Default::default()
            };
            budget
                .listing
                .push(format!("{}   ·   {}", entry.name(), meta.size()));
        }
        let mut out = File::create_new(&child)?;
        let count = io::copy(&mut entry.take(remaining + 1), &mut out)
            .map_err(|_| Problem::invalid(INVALID_ZIP))?;
        drop(out);
        ensure(count <= remaining, EXPANSION)?;
        ensure(count == size, INVALID_ZIP)?;
        budget.bytes += count;
        if ext == "zip" {
            unpack(&child, dir, depth + 1, budget)?;
        }
    }
    Ok(())
}

fn unavailable() -> Problem {
    Problem(StatusCode::SERVICE_UNAVAILABLE,
          "Pemindai virus belum dapat menyelesaikan pemeriksaan. Berkas belum disimpan. Coba lagi nanti.".into())
}

fn scanner() -> Result<(PathBuf, bool)> {
    if let Some(value) = std::env::var_os("LUMINA_CLAMSCAN").filter(|p| !p.is_empty()) {
        let path = PathBuf::from(value);
        if !path.is_absolute() || !path.is_file() {
            return Err(unavailable());
        }
        return Ok((path, false));
    }
    #[cfg(windows)]
    {
        for (name, suffix) in [
            (
                "ProgramData",
                r"Microsoft\Windows Defender\Platform\CurrentVersion\MpCmdRun.exe",
            ),
            ("ProgramFiles", r"Windows Defender\MpCmdRun.exe"),
        ] {
            if let Some(path) = std::env::var_os(name)
                .map(PathBuf::from)
                .map(|p| p.join(suffix))
            {
                if path.is_absolute() && path.is_file() {
                    return Ok((path, true));
                }
            }
        }
    }
    #[cfg(not(windows))]
    for name in [
        "/usr/bin/clamscan",
        "/usr/local/bin/clamscan",
        "/opt/homebrew/bin/clamscan",
    ] {
        let path = PathBuf::from(name);
        if path.is_file() {
            return Ok((path, false));
        }
    }
    Err(unavailable())
}

fn scan_outcome(code: Option<i32>, defender: bool) -> Result<()> {
    match code {
        Some(0) => Ok(()),
        Some(n) if n == if defender { 2 } else { 1 } => Err(Problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Berkas ditolak oleh pemindai virus. Periksa berkas atau pilih berkas lain.".into(),
        )),
        _ => Err(unavailable()),
    }
}

fn scan_directory(dir: &Path) -> Result<()> {
    let (exe, defender) = scanner()?;
    let mut process = Process::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        process.creation_flags(0x08000000);
    }
    let folder = std::path::absolute(dir)?;
    if defender {
        process
            .args(["-Scan", "-ScanType", "3", "-File"])
            .arg(folder)
            .arg("-DisableRemediation");
    } else {
        process
            .args([
                "--recursive=yes",
                "--infected",
                "--no-summary",
                "--alert-encrypted=yes",
                "--alert-exceeds-max=yes",
            ])
            .arg(folder);
    }
    let mut child = process
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| unavailable())?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return scan_outcome(status.code(), defender),
            Ok(None) if start.elapsed() < Duration::from_secs(60) => {
                std::thread::sleep(Duration::from_millis(80))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(unavailable());
            }
        }
    }
}

fn verify(path: &Path, digest: &str) -> Result<Option<Document>> {
    let dir = path.parent().ok_or_else(unavailable)?;
    let mut budget = ArchiveBudget::default();
    let zip = path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("zip"));
    if zip {
        unpack(path, dir, 1, &mut budget)?;
    }
    scan_directory(dir)?;
    // Require the original bytes to survive the scan unchanged.
    let mut file = File::open(path).map_err(|_| unavailable())?;
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash)?;
    ensure(
        format!("{:x}", hash.finalize()) == digest,
        "Berkas berubah saat diperiksa. Silakan unggah kembali.",
    )?;
    if !zip {
        return Ok(None);
    }
    if budget.listing.is_empty() {
        budget.listing.push("Arsip kosong".into());
    }
    Ok(Some(Document {
        pages: budget
            .listing
            .chunks(60)
            .map(|lines| lines.join("\n"))
            .collect(),
        start: 0,
    }))
}

pub(super) async fn scan(
    dir: tempfile::TempDir,
    path: PathBuf,
    digest: String,
) -> Result<(tempfile::TempDir, Option<Document>)> {
    let permit = tokio::time::timeout(Duration::from_secs(90), SCANS.acquire())
        .await
        .map_err(|_| unavailable())?
        .map_err(|_| unavailable())?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let listing = verify(&path, &digest)?;
        Ok((dir, listing))
    })
    .await
    .map_err(Problem::system)?
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};

    fn zip_file(name: &str, data: &[u8]) -> Vec<u8> {
        let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
        output
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        output.write_all(data).unwrap();
        output.finish().unwrap().into_inner()
    }

    #[test]
    fn scanner_requires_explicit_success() {
        for defender in [true, false] {
            assert!(scan_outcome(Some(0), defender).is_ok());
            assert!(matches!(
                scan_outcome(Some(if defender { 2 } else { 1 }), defender),
                Err(Problem(StatusCode::UNPROCESSABLE_ENTITY, _))
            ));
            for code in [None, Some(3), Some(-1)] {
                assert!(matches!(
                    scan_outcome(code, defender),
                    Err(Problem(StatusCode::SERVICE_UNAVAILABLE, _))
                ));
            }
        }
    }

    #[test]
    fn archive_entries_are_checked_and_extracted_only_under_generated_names() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("original.zip");
        let code = b"fn main() {}";
        std::fs::write(&path, zip_file("src/main.rs", code))?;
        let mut budget = ArchiveBudget::default();
        unpack(&path, dir.path(), 1, &mut budget)?;
        assert_eq!(std::fs::read(dir.path().join("item-1.rs"))?, code);
        assert!(!dir.path().join("src").exists());
        assert!(budget.listing[0].starts_with("src/main.rs"));
        Ok(())
    }

    #[test]
    fn unsafe_malformed_or_excessive_archives_are_not_accepted() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("original.zip");
        let check = |bytes: Vec<u8>, budget: &mut ArchiveBudget| -> Result<()> {
            std::fs::write(&path, bytes)?;
            unpack(&path, dir.path(), 1, budget)
        };
        assert!(check(vec![1, 2], &mut Default::default()).is_err());
        assert!(check(
            zip_file("../invalid.txt", b"invalid"),
            &mut Default::default()
        )
        .is_err());
        assert!(check(
            zip_file("data", b"1"),
            &mut ArchiveBudget {
                bytes: MAX_EXPANDED,
                ..Default::default()
            }
        )
        .is_err());
        assert!(check(
            zip_file("data", b"1"),
            &mut ArchiveBudget {
                entries: 2000,
                ..Default::default()
            }
        )
        .is_err());
        let mut bytes = zip_file("a.py", b"print(1)");
        for _ in 0..3 {
            bytes = zip_file("item.zip", &bytes);
        }
        assert!(check(bytes, &mut Default::default()).is_err());
        Ok(())
    }
}
