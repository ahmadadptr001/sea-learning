use super::*;
use notifications::{notify, Category};
use std::collections::HashSet;

pub(super) fn clean(text: &str) -> String {
    ammonia::Builder::default()
        .tags(
            [
                "p",
                "b",
                "i",
                "strong",
                "em",
                "u",
                "br",
                "ol",
                "ul",
                "li",
                "a",
                "h2",
                "h3",
                "div",
                "blockquote",
            ]
            .into_iter()
            .collect(),
        )
        .url_schemes(["http", "https"].into_iter().collect())
        .clean(text)
        .to_string()
}

pub fn save(
    con: &Connection,
    c: &mut Class,
    me: &Person,
    mut task: Task,
    mode: SaveMode,
) -> Result<ResponseData> {
    allow(me.teacher())?;
    let old = if task.id == 0 {
        None
    } else {
        Some(c.task(task.id).ok_or_else(Problem::missing)?)
    };
    let live = old.is_some_and(Task::live);
    let publishing = matches!(mode, SaveMode::Schedule(_) | SaveMode::Publish);
    let editing = mode == SaveMode::Auto && old.is_some_and(|t| t.state != Visibility::Draft);
    let taken = old.is_some_and(|t| t.works.values().any(|w| !w.versions.is_empty()));
    ensure(
        !live || publishing || editing,
        "Tugas aktif tidak bisa diubah menjadi draf.",
    )?;
    ensure(
        !live || !matches!(mode, SaveMode::Schedule(_)),
        "Tugas sudah diterbitkan.",
    )?;
    ensure(
        task.title.chars().count() <= 100,
        "Judul maksimal 100 karakter.",
    )?;
    ensure(
        task.instructions.len() <= 100_000,
        "Instruksi terlalu panjang.",
    )?;
    task.title = task.title.trim().into();
    task.instructions = clean(&task.instructions);
    task.targets.sort_unstable();
    task.targets.dedup();
    ensure(
        task.targets
            .iter()
            .all(|id| c.students().any(|p| p.id == *id)),
        "Periksa penerima tugas.",
    )?;
    ensure(
        task.topic == 0 || c.topics.iter().any(|t| t.id == task.topic),
        "Topik tidak ditemukan.",
    )?;
    ensure(
        task.rubric.len() <= 20
            && task
                .rubric
                .iter()
                .all(|r| r.max <= 100_000 && r.name.chars().count() <= 80),
        "Periksa kembali rubrik penilaian.",
    )?;
    if publishing {
        ensure(!task.title.is_empty(), "Judul wajib diisi.")?;
        ensure(
            task.points > 0 && task.points <= 100_000,
            "Poin harus antara 1 dan 100.000.",
        )?;
        ensure(
            task.due == 0 || task.due > now() || old.is_some_and(|t| live && t.due == task.due),
            "Tenggat tidak boleh di masa lalu.",
        )?;
        if !task.rubric.is_empty() {
            ensure(
                task.rubric
                    .iter()
                    .all(|r| !r.name.trim().is_empty() && r.max > 0),
                "Isi nama dan poin setiap kriteria.",
            )?;
            ensure(
                task.rubric.iter().map(|r| r.max).sum::<u32>() == task.points,
                "Total poin rubrik harus sama dengan poin tugas.",
            )?;
        }
    }
    // A composer draft must not be able to forge an owner's calendar order.
    task.calendar_order = old
        .filter(|t| t.due == task.due)
        .map(|t| t.calendar_order.clone())
        .unwrap_or_default();
    if let Some(prev) = old {
        if taken {
            ensure(
                prev.points == task.points && json(&prev.rubric)? == json(&task.rubric)?,
                "Poin dan rubrik dikunci setelah ada penyerahan.",
            )?;
            ensure(
                prev.works
                    .iter()
                    .all(|(id, w)| w.versions.is_empty() || task.assigned(*id)),
                "Penerima yang sudah menyerahkan tidak bisa dikeluarkan dari tugas.",
            )?;
        }
        task.author = prev.author;
        task.works = prev.works.clone();
        task.comments = prev.comments.clone();
    } else {
        task.id = next_id();
        task.author = me.id;
        task.works.clear();
        task.comments.clear();
    }
    task.files = files::check_all(
        con,
        c.id,
        me,
        task.files,
        old.map_or(&[], |t| t.files.as_slice()),
    )?;
    task.deleted = false;
    task.updated = now();
    // Autosaves must not publish partial edits or cancel a previously set schedule.
    if editing {
        task.comments.clear();
        task.works.clear();
        con.execute("INSERT INTO task_edits VALUES(?,?,?,?) ON CONFLICT(classroom,user_id,task) DO UPDATE SET payload=excluded.payload",
            params![c.id, me.id, task.id, json(&task)?])?;
        return Ok(ResponseData::id(task.id, "Perubahan belum diterbitkan"));
    }
    con.execute(
        "DELETE FROM task_edits WHERE classroom=? AND user_id=? AND task=?",
        [c.id, me.id, task.id],
    )?;
    let message = match mode {
        SaveMode::Auto | SaveMode::Draft => {
            task.state = Visibility::Draft;
            task.publish_at = 0;
            "Draf disimpan"
        }
        SaveMode::Schedule(at) => {
            ensure(
                at > now() && (task.due == 0 || task.due > at),
                "Jadwalkan sebelum tenggat dan setelah waktu sekarang.",
            )?;
            task.state = Visibility::Scheduled;
            task.publish_at = at;
            "Tugas dijadwalkan"
        }
        SaveMode::Publish => {
            task.state = Visibility::Published;
            task.publish_at = old.filter(|t| t.live()).map_or_else(now, |t| t.publish_at);
            notifications::task_update(con, c, &task, !live)?;
            if live {
                "Tugas diperbarui"
            } else {
                "Tugas dibagikan"
            }
        }
    };
    let id = task.id;
    if let Some(slot) = c.tasks.iter_mut().find(|t| t.id == id) {
        *slot = task;
    } else {
        c.tasks.insert(0, task);
    }
    Ok(ResponseData::id(id, message))
}

pub fn submit(
    con: &Connection,
    c: &mut Class,
    me: &Person,
    id: Id,
    files: Vec<Attachment>,
    mode: SubmitMode,
) -> Result<ResponseData> {
    allow(!me.teacher())?;
    let task = c
        .tasks
        .iter_mut()
        .find(|t| t.id == id && t.live() && t.assigned(me.id))
        .ok_or_else(Problem::missing)?;
    let overdue = task.overdue(now());
    let w = task.works.entry(me.id).or_default();
    ensure(!w.returned, "Tugas sudah dinilai.")?;
    let revision = w.revision;
    ensure(
        !overdue || task.late || revision,
        "Tenggat sudah lewat. Guru tidak mengizinkan penyerahan terlambat.",
    )?;
    if mode == SubmitMode::Withdraw {
        ensure(w.handed_in(), "Belum ada penyerahan.")?;
        w.submitted = 0;
        w.late = false;
        w.grade = Grade::default();
        w.similarity = None;
        return Ok(ResponseData::message("Penyerahan dibatalkan"));
    }
    ensure(
        !w.handed_in() || (task.edit && mode == SubmitMode::Submit),
        "Batalkan penyerahan sebelum mengedit.",
    )?;
    let checked = files::check_all(con, c.id, me, files, &w.files)?;
    answers::check_receipts(con, c.id, me.id, &checked)?;
    w.files = checked;
    if mode == SubmitMode::Draft {
        return Ok(ResponseData::message("Lampiran disimpan"));
    }
    ensure(
        !w.files.is_empty(),
        "Tambahkan berkas atau tautan sebelum menyerahkan.",
    )?;
    w.submitted = now();
    w.late = overdue;
    w.revision = false;
    w.grade = Grade::default();
    w.versions.push(Submission {
        files: w.files.clone(),
        at: w.submitted,
    });
    w.similarity = if task.similarity {
        similarity(con, c.id, id, me.id, &w.files)?
    } else {
        None
    };
    let title = format!("{} menyerahkan {}", me.name, task.title);
    for p in c.teachers() {
        notify(
            con,
            p.id,
            Some(c.id),
            &title,
            &c.href(&format!("tugas/{id}/{}", me.id)),
            Category::Update,
            None,
        )?;
    }
    Ok(ResponseData::id(id, "Tugas diserahkan"))
}

/// Compare word triples with other submitted work in this assignment only.
/// A high overlap is a cue for teacher review, never an automatic grade.
fn similarity(
    con: &Connection,
    class: Id,
    task: Id,
    student: Id,
    files: &[Attachment],
) -> Result<Option<u8>> {
    fn terms(con: &Connection, files: &[Attachment]) -> Result<(HashSet<String>, HashSet<String>)> {
        let mut terms = HashSet::new();
        let mut hashes = HashSet::new();
        for f in files.iter().filter(|a| !a.key.is_empty()) {
            let (digest, preview): (String, Option<String>) = con.query_row(
                "SELECT digest,preview FROM files WHERE key=?",
                [&f.key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            hashes.insert(digest);
            if let Some(s) = preview {
                let doc: Document = parse(&s)?;
                let text = doc.pages.join(" ").to_lowercase();
                let words: Vec<_> = text
                    .split(|c: char| !c.is_alphanumeric())
                    .filter(|s| !s.is_empty())
                    .take(12000)
                    .collect();
                terms.extend(words.windows(3).map(|w| w.join(" ")));
            }
        }
        Ok((terms, hashes))
    }
    let (own, hashes) = terms(con, files)?;
    let mut best = None;
    let mut q =
        con.prepare("SELECT payload FROM work WHERE classroom=? AND task=? AND student<>?")?;
    for row in q.query_map([class, task, student], |r| r.get::<_, String>(0))? {
        let w: Work = parse(&row?)?;
        if !w.handed_in() {
            continue;
        }
        let (other, digests) = terms(con, &w.files)?;
        if !hashes.is_disjoint(&digests) {
            return Ok(Some(100));
        }
        if !own.is_empty() && !other.is_empty() {
            let pct = (100 * own.intersection(&other).count() / own.len()) as u8;
            best = Some(best.unwrap_or(0).max(pct));
        }
    }
    Ok(best)
}

#[allow(clippy::too_many_arguments)]
pub fn grade(
    con: &Connection,
    c: &mut Class,
    me: &Person,
    id: Id,
    student: Id,
    version: usize,
    mut grade: Grade,
    mode: GradeMode,
) -> Result<ResponseData> {
    allow(me.teacher() && c.students().any(|p| p.id == student))?;
    let task = c
        .tasks
        .iter_mut()
        .find(|t| t.id == id && t.live() && t.assigned(student))
        .ok_or_else(Problem::missing)?;
    let w = task
        .works
        .get_mut(&student)
        .filter(|w| w.handed_in())
        .ok_or_else(|| Problem::invalid("Siswa belum menyerahkan."))?;
    if w.versions.len() != version || (w.returned && mode == GradeMode::Draft) {
        return Err(Problem::conflict());
    }
    ensure(
        grade.feedback.len() <= 9000 && grade.notes.len() <= 100,
        "Umpan balik terlalu panjang.",
    )?;
    if !task.rubric.is_empty() {
        grade.levels.resize(task.rubric.len(), None);
        let mut score = 0;
        for (r, level) in task.rubric.iter().zip(&grade.levels) {
            if let Some(value) = level {
                ensure(r.levels().contains(value), "Level rubrik tidak valid.")?;
                score += *value;
            } else if mode == GradeMode::Return {
                return Err(Problem::invalid("Pilih level untuk semua kriteria."));
            }
        }
        grade.score = Some(score);
    } else {
        grade.levels.clear();
        ensure(
            grade.score.is_none_or(|s| s <= task.points),
            "Nilai melebihi poin maksimum.",
        )?;
        ensure(
            mode != GradeMode::Return || grade.score.is_some(),
            "Masukkan nilai sebelum mengembalikan.",
        )?;
    }
    let mut existing = w.grade.notes.clone();
    grade.notes = grade
        .notes
        .into_iter()
        .map(|note| {
            ensure(
                w.files
                    .iter()
                    .any(|f| !f.key.is_empty() && f.key == note.file),
                "Berkas komentar tidak ditemukan.",
            )?;
            if let Some(index) = existing.iter().position(|n| {
                (n.comment.id == note.comment.id
                    || (note.comment.id == 0 && n.comment.author == me.id))
                    && n.page == note.page
                    && n.file == note.file
                    && n.quote == note.quote
                    && n.offset == note.offset
                    && n.comment.body == note.comment.body
            }) {
                Ok(existing.remove(index))
            } else {
                classroom::checked_note(note, me.id)
            }
        })
        .collect::<Result<Vec<_>>>()?;
    // A second teacher may grade the same work, but cannot delete a colleague's comments.
    allow(existing.iter().all(|n| n.comment.author == me.id))?;
    let author = if w.grade.feedback_author != 0 {
        w.grade.feedback_author
    } else {
        task.author
    };
    allow(w.grade.feedback.is_empty() || author == me.id || w.grade.feedback == grade.feedback)?;
    grade.feedback_author = if grade.feedback.is_empty() {
        0
    } else if w.grade.feedback == grade.feedback {
        author
    } else {
        me.id
    };
    grade.revision_message = 0;
    w.grade = grade;
    let label = match mode {
        GradeMode::Draft => return Ok(ResponseData::message("Tersimpan otomatis")),
        GradeMode::Return => {
            w.returned = true;
            "Nilai dikembalikan"
        }
        GradeMode::Revise => {
            w.submitted = 0;
            w.returned = false;
            w.revision = true;
            w.late = false;
            w.grade.score = None;
            w.grade.levels.clear();
            let note = if w.grade.feedback.trim().is_empty() {
                "Silakan perbaiki dan serahkan kembali."
            } else {
                w.grade.feedback.trim()
            };
            w.grade.revision_message = next_id();
            w.messages.push(Comment {
                id: w.grade.revision_message,
                author: me.id,
                at: now(),
                body: format!("Minta revisi · {note}"),
            });
            "Revisi diminta"
        }
    };
    notify(
        con,
        student,
        Some(c.id),
        &format!("{label} · {}", task.title),
        &format!("/dashboard/tugas/{}/{id}", c.id),
        Category::Private,
        None,
    )?;
    Ok(ResponseData::message(label))
}
