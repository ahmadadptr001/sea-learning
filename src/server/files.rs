use super::*;
use axum::extract::{Multipart, Path, Request};
use std::io::Read;
use tokio::io::AsyncWriteExt;
use tower_http::services::ServeFile;

fn attachment(row: &rusqlite::Row<'_>) -> rusqlite::Result<Attachment> {
    Ok(Attachment {
        key: row.get("key")?,
        name: row.get("name")?,
        size: row.get("size")?,
        uploaded: row.get("uploaded")?,
        url: String::new(),
    })
}

pub fn check_all(
    con: &Connection,
    class: Id,
    me: &Person,
    input: Vec<Attachment>,
    existing: &[Attachment],
) -> Result<Vec<Attachment>> {
    ensure(input.len() <= 20, "Maksimal 20 lampiran.")?;
    input
        .into_iter()
        .map(|f| check(con, class, me, f, existing))
        .collect()
}
pub fn check(
    con: &Connection,
    class: Id,
    me: &Person,
    f: Attachment,
    existing: &[Attachment],
) -> Result<Attachment> {
    if !f.url.is_empty() {
        let url =
            url::Url::parse(f.url.trim()).map_err(|_| Problem::invalid("Tautan tidak valid."))?;
        ensure(
            matches!(url.scheme(), "https" | "http")
                && url.host_str().is_some()
                && f.url.len() <= 2048,
            "Gunakan tautan http atau https.",
        )?;
        let name = if f.name.trim().is_empty() {
            url.host_str().unwrap_or("Tautan").to_string()
        } else {
            required(&f.name, 180)?
        };
        return Ok(Attachment {
            url: url.to_string(),
            name,
            uploaded: now(),
            ..Default::default()
        });
    }
    let (file, owner): (Attachment, Id) = con.query_row(
        "SELECT * FROM files WHERE key=? AND classroom=?",
        params![f.key, class],
        |r| Ok((attachment(r)?, r.get("owner")?)),
    )?;
    if owner != me.id && !existing.iter().any(|a| a.key == file.key) {
        // Co-teachers can attach existing lesson files, never another student's submission.
        allow(
            me.teacher()
                && con.exists(
                    "SELECT 1 FROM content c, json_each(c.payload,'$.files') f
            WHERE classroom=? AND kind IN ('material','task') AND json_extract(f.value,'$.key')=?",
                    params![class, file.key],
                )?,
        )?;
    }
    Ok(file)
}

fn mime(ext: &str) -> &'static str {
    match ext {
        "pdf" => "application/pdf",
        "doc" => "application/msword",
        "xls" => "application/vnd.ms-excel",
        "ppt" => "application/vnd.ms-powerpoint",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "webp" => "image/webp",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "txt" => "text/plain; charset=utf-8",
        "csv" => "text/csv; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn validate(ext: &str, bytes: &[u8]) -> Result<()> {
    let valid = match ext {
        "pdf" => bytes.starts_with(b"%PDF-"),
        "doc" | "xls" | "ppt" => {
            bytes.starts_with(&[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1])
        }
        "docx" | "pptx" | "xlsx" => bytes.starts_with(b"PK\x03\x04"),
        "jpg" | "jpeg" => bytes.starts_with(&[255, 216, 255]),
        "png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "webp" => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"),
        "webm" => bytes.starts_with(&[26, 69, 223, 163]),
        "mp4" => bytes.get(4..8) == Some(b"ftyp"),
        "mp3" => bytes.starts_with(b"ID3") || bytes.starts_with(&[255]),
        "txt" | "csv" => !bytes.contains(&0),
        _ => false,
    };
    ensure(
        valid,
        "Isi berkas tidak sesuai format. Pilih berkas yang valid.",
    )
}

pub async fn upload(
    State(db): State<Database>,
    headers: HeaderMap,
    Path(class): Path<Id>,
    body: Multipart,
) -> Result<Json<Attachment>> {
    receive(db, headers, class, None, body).await
}

pub async fn answer(
    State(db): State<Database>,
    headers: HeaderMap,
    Path((class, task)): Path<(Id, Id)>,
    body: Multipart,
) -> Result<Json<Attachment>> {
    receive(db, headers, class, Some(task), body).await
}

async fn receive(
    db: Database,
    headers: HeaderMap,
    class: Id,
    task: Option<Id>,
    mut body: Multipart,
) -> Result<Json<Attachment>> {
    let key = cookie(&headers);
    let initial = key.clone();
    let me = db
        .run(move |con| {
            let user = db::user(con, &initial)?;
            if let Some(id) = task {
                answers::authorize(con, &user, class, id)?;
            } else if class != 0 {
                allow(con.exists(
                    "SELECT 1 FROM members m JOIN classrooms c ON m.classroom=c.id
                WHERE m.user_id=? AND m.classroom=? AND c.archived=0",
                    [user.id, class],
                )?)?;
            }
            Ok(user)
        })
        .await?;
    let interrupted = if task.is_some() {
        "Unggahan terputus atau melebihi 10 MB."
    } else {
        "Unggahan terputus atau melebihi 100 MB."
    };
    let mut field = body
        .next_field()
        .await
        .map_err(|_| Problem::invalid(interrupted))?
        .ok_or_else(|| Problem::invalid("Pilih berkas."))?;
    let name = field
        .file_name()
        .unwrap_or_default()
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned();
    ensure(
        !name.is_empty()
            && name != "."
            && name != ".."
            && !name.chars().any(char::is_control)
            && name.chars().count() <= 200,
        "Nama berkas tidak valid.",
    )?;
    let mut f = Attachment {
        key: token(),
        name,
        uploaded: now(),
        ..Default::default()
    };
    let ext = f.ext();
    ensure(
        task.is_some() || mime(&ext) != "application/octet-stream",
        "Format berkas belum didukung.",
    )?;
    let limit = if task.is_some() {
        MAX_ANSWER_BYTES
    } else if class == 0 {
        ensure(
            matches!(ext.as_str(), "png" | "webp" | "jpg" | "jpeg"),
            "Gunakan gambar PNG, JPG atau WebP.",
        )?;
        5 * 1024 * 1024
    } else {
        MAX_FILE_BYTES
    };
    let stage = tempfile::Builder::new()
        .prefix(".upload-")
        .tempdir_in(db.root.as_ref())?;
    let path = stage
        .path()
        .join(format!("file.{}", answers::suffix(&f.name)));
    let mut output = tokio::fs::File::create_new(&path).await?;
    let mut digest = Sha256::new();
    let mut head = Vec::new();
    let write: Result<()> = async {
        while let Some(chunk) = field
            .chunk()
            .await
            .map_err(|_| Problem::invalid(interrupted))?
        {
            f.size += chunk.len() as u64;
            ensure(
                f.size <= limit,
                if task.is_some() {
                    answers::TOO_LARGE
                } else if class == 0 {
                    "Foto maksimal 5 MB."
                } else {
                    "Ukuran maksimal 100 MB."
                },
            )?;
            if head.len() < 64 {
                head.extend_from_slice(&chunk[..chunk.len().min(64 - head.len())]);
            }
            digest.update(&chunk);
            output.write_all(&chunk).await?;
        }
        ensure(f.size > 0, "Berkas kosong.")?;
        if mime(&ext) != "application/octet-stream" {
            validate(&ext, &head)?;
        }
        output.flush().await?;
        Ok(())
    }
    .await;
    drop(output);
    write?;
    let digest = format!("{:x}", digest.finalize());
    let (_stage, listing) = if task.is_some() {
        answers::scan(stage, path.clone(), digest.clone()).await?
    } else {
        (stage, None)
    };
    let stored = f.clone();
    let destination = db.file(&f.key);
    let result = db.run(move |con| {
        let preview = listing.or_else(||preview(&path, &stored));
        let tx = con.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let current = db::user(&tx,&key)?;
        allow(me.id==current.id)?;
        if let Some(id) = task {
            answers::authorize(&tx,&current,class,id)?;
        } else if class!=0 {
            allow(tx.exists("SELECT 1 FROM members m JOIN classrooms c ON m.classroom=c.id WHERE m.user_id=? AND m.classroom=? AND c.archived=0", [me.id, class])?)?;
        }
        save_file(&tx,me.id,(class!=0).then_some(class),&stored,preview,digest.clone())?;
        if task.is_some() {
            answers::record(&tx,&stored.key,&digest)?;
        }
        std::fs::rename(path,&destination)?;
        if let Err(e)=tx.commit(){
            let _=std::fs::remove_file(&destination);
            return Err(e.into());
        }
        Ok(())
    }).await;
    result?;
    Ok(Json(f))
}

pub fn save_file(
    con: &Connection,
    owner: Id,
    class: Option<Id>,
    f: &Attachment,
    doc: Option<Document>,
    digest: String,
) -> Result<()> {
    con.execute("INSERT INTO files(key,owner,classroom,name,size,uploaded,preview,digest) VALUES(?,?,?,?,?,?,?,?)",
        params![f.key,owner,class,f.name,f.size,f.uploaded,doc.map(|d|json(&d)).transpose()?,digest])?;
    Ok(())
}

fn preview(path: &std::path::Path, f: &Attachment) -> Option<Document> {
    if f.size > 16 * 1024 * 1024 {
        return None;
    }
    let ext = f.ext();
    if f.source_code() {
        let source = std::fs::read_to_string(path).ok()?;
        if source.contains('\0') {
            return None;
        }
        let mut lines = source.split_inclusive('\n').peekable();
        let mut pages = Vec::new();
        let mut left = 500_000usize;
        while lines.peek().is_some() && left > 0 {
            let mut page = String::new();
            for line in lines.by_ref().take(100) {
                let size = line.len().min(left);
                page.push_str(&line[..line.floor_char_boundary(size)]);
                left -= size;
                if left == 0 {
                    break;
                }
            }
            pages.push(page);
        }
        if source.len() > 500_000 {
            pages.push("Pratinjau dipersingkat. Unduh berkas untuk membaca kode lengkap.".into());
        }
        return Some(Document { pages, start: 0 });
    }
    let pages = match ext.as_str() {
        "pdf" => std::panic::catch_unwind(|| pdf_extract::extract_text_by_pages(path))
            .ok()?
            .ok()?,
        "docx" | "pptx" => office(path, ext == "pptx")?,
        "txt" | "csv" => paginate(&std::fs::read_to_string(path).ok()?),
        _ => return None,
    };
    if pages.iter().all(|s| s.trim().is_empty()) {
        return None;
    }
    let mut left = 500_000;
    let mut bounded = Vec::new();
    for page in pages.into_iter().take(300) {
        let text: String = page.trim().chars().take(left).collect();
        left = left.saturating_sub(text.chars().count());
        bounded.push(text);
        if left == 0 {
            break;
        }
    }
    Some(Document {
        pages: bounded,
        start: 0,
    })
}

fn paginate(text: &str) -> Vec<String> {
    let mut pages = Vec::new();
    let mut page = String::new();
    for line in text.lines() {
        if page.len() + line.len() > 1900 && !page.is_empty() {
            pages.push(std::mem::take(&mut page));
        }
        page.push_str(line);
        page.push('\n');
    }
    if !page.trim().is_empty() {
        pages.push(page);
    }
    pages
}

fn office(path: &std::path::Path, slides: bool) -> Option<Vec<String>> {
    use quick_xml::{events::Event, Reader};
    let mut archive = zip::ZipArchive::new(std::fs::File::open(path).ok()?).ok()?;
    let mut pages = Vec::new();
    let mut remaining = 8 * 1024 * 1024u64;
    for page in 1..=300 {
        let file = if slides {
            format!("ppt/slides/slide{page}.xml")
        } else {
            "word/document.xml".to_string()
        };
        let Ok(entry) = archive.by_name(&file) else {
            break;
        };
        if entry.size() > remaining {
            break;
        }
        let mut xml = String::new();
        entry.take(remaining).read_to_string(&mut xml).ok()?;
        remaining -= xml.len() as u64;
        let mut reader = Reader::from_str(&xml);
        let mut text = String::new();
        let mut inside = false;
        loop {
            match reader.read_event().ok()? {
                Event::Start(e) if e.local_name().as_ref() == b"t" => inside = true,
                Event::End(e) if e.local_name().as_ref() == b"t" => inside = false,
                Event::End(e) if e.local_name().as_ref() == b"p" => text.push('\n'),
                Event::Empty(e) if e.local_name().as_ref() == b"br" => text.push('\n'),
                Event::Text(e) if inside => text.push_str(&e.xml_content().ok()?),
                Event::GeneralRef(e) if inside => {
                    let entity = format!("&{};", e.decode().ok()?);
                    text.push_str(&quick_xml::escape::unescape(&entity).ok()?);
                }
                Event::Eof => break,
                _ => {}
            }
        }
        if !slides {
            return Some(paginate(&text));
        }
        pages.push(text);
    }
    Some(pages)
}

pub(super) enum Access {
    Preview,
    Inline,
    Download,
}

/// Authorize the actual attachment, even for direct URLs and media range requests.
pub(super) fn access(
    con: &Connection,
    key: &str,
    me: &Person,
    purpose: Access,
) -> Result<Attachment> {
    let (f, class, owner): (Attachment, Option<Id>, Id) =
        con.query_row("SELECT * FROM files WHERE key=?", [key], |r| {
            Ok((attachment(r)?, r.get("classroom")?, r.get("owner")?))
        })?;
    let Some(id) = class else {
        allow(
            me.id == owner
                || con.exists(
                    "SELECT 1 FROM members a JOIN members b ON a.classroom=b.classroom
            JOIN users u ON b.user_id=u.id WHERE a.user_id=? AND b.user_id=? AND u.photo=?",
                    params![me.id, owner, key],
                )?,
        )?;
        return Ok(f);
    };
    let c = db::visible(db::load(con, id, Some(me))?, me);
    if owner == me.id {
        return Ok(f);
    }
    let matches = |a: &Attachment| a.key == key;
    let mut lessons = c.materials.iter().filter(|m| m.files.iter().any(matches));
    let attached = c.tasks.iter().any(|t| t.files.iter().any(matches))
        || c.posts.iter().any(|p| p.files.iter().any(matches));
    let submitted = me.teacher()
        && c.tasks.iter().any(|t| {
            t.works
                .values()
                .any(|w| w.versions.iter().any(|v| v.files.iter().any(matches)))
        });
    allow(lessons.clone().next().is_some() || attached || submitted)?;
    // Media controls require an inline stream. Documents use a separate viewer
    // route, so a bare document URL must follow the download permission too.
    let source = match purpose {
        Access::Preview => false,
        Access::Inline => f.office() || matches!(f.ext().as_str(), "txt" | "csv" | "pdf"),
        Access::Download => true,
    };
    if source && !me.teacher() {
        allow(lessons.all(|m| m.download))?;
    }
    Ok(f)
}

pub async fn document(
    State(db): State<Database>,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<Json<Document>> {
    let cookie = cookie(&headers);
    db.run(move |con| {
        let me = db::user(con, &cookie)?;
        let f = access(con, &key, &me, Access::Preview)?;
        allow(f.source_code() || matches!(f.ext().as_str(), "txt" | "csv" | "zip"))?;
        let doc: Option<String> =
            con.query_row("SELECT preview FROM files WHERE key=?", [key], |r| r.get(0))?;
        Ok(Json(if let Some(s) = doc {
            parse(&s)?
        } else {
            Document::default()
        }))
    })
    .await
}
pub async fn download(
    State(db): State<Database>,
    Path(key): Path<String>,
    request: Request,
) -> Result<Response> {
    let cookie = cookie(request.headers());
    let download =
        url::form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
            .any(|(name, value)| name == "unduh" && value == "1");
    let f = db
        .run(move |con| {
            let me = db::user(con, &cookie)?;
            access(
                con,
                &key,
                &me,
                if download {
                    Access::Download
                } else {
                    Access::Inline
                },
            )
        })
        .await?;
    let mut response = ServeFile::new(db.file(&f.key))
        .try_call(request)
        .await?
        .into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(mime(&f.ext())),
    );
    // Unrecognized formats and source files are always attachments. Their
    // safe, escaped text preview is served separately as JSON.
    let force = mime(&f.ext()) == "application/octet-stream";
    if force {
        headers.insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("sandbox; default-src 'none'"),
        );
    }
    let disposition = if download || force {
        "attachment"
    } else {
        "inline"
    };
    let name: String = url::form_urlencoded::byte_serialize(f.name.as_bytes())
        .collect::<String>()
        .replace('+', "%20");
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("{disposition}; filename*=UTF-8''{name}"))
            .map_err(Problem::system)?,
    );
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    Ok(response)
}

pub fn cleanup(con: &Connection, db: &Database) -> Result<()> {
    con.execute("DELETE FROM content WHERE kind='material' AND json_extract(payload,'$.deleted_at') BETWEEN 1 AND ?",[now()-15])?;
    // Grace period for uploads still being attached in the composer.
    con.execute("DELETE FROM files WHERE uploaded<? AND key NOT IN (SELECT photo FROM users)
        AND NOT EXISTS(SELECT 1 FROM content WHERE content.classroom=files.classroom AND instr(content.payload,files.key)>0)
        AND NOT EXISTS(SELECT 1 FROM task_edits e WHERE e.classroom=files.classroom AND instr(e.payload,files.key)>0)
        AND NOT EXISTS(SELECT 1 FROM work WHERE work.classroom=files.classroom AND instr(work.payload,files.key)>0)",[now()-86400])?;
    for entry in std::fs::read_dir(db.root.join("files"))?.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.len() == 64
            && name.bytes().all(|b| b.is_ascii_hexdigit())
            && entry
                .metadata()?
                .modified()?
                .elapsed()
                .is_ok_and(|d| d.as_secs() > 3600)
            && !con.exists("SELECT 1 FROM files WHERE key=?", [&name])?
        {
            preview::forget(db, &name)?;
            std::fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}
