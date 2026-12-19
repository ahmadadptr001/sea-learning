use super::*;
use notifications::{notify, Category};

fn new_code(con: &Connection) -> Result<String> {
    const CHARS: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    loop {
        let code: String = (0..7)
            .map(|_| CHARS[rand::random_range(0..CHARS.len())] as char)
            .collect();
        if !con.exists("SELECT 1 FROM classrooms WHERE code=?", [&code])? {
            return Ok(code);
        }
    }
}
fn settings(mut info: Settings) -> Result<Settings> {
    info.name = required(&info.name, 100)?;
    ensure(
        info.theme.is_none_or(|v| v < COLORS.len()),
        "Warna tema tidak tersedia.",
    )?;
    for label in [
        &mut info.subject,
        &mut info.section,
        &mut info.room,
        &mut info.semester,
    ] {
        *label = label.trim().to_owned();
        ensure(
            label.chars().count() <= 80,
            "Gunakan paling banyak 80 karakter.",
        )?;
    }
    Ok(info)
}

pub fn apply(con: &Connection, me: &Person, input: Command) -> Result<ResponseData> {
    match input {
        Command::Create(info) => {
            allow(me.teacher())?;
            let count: usize = con.query_row(
                "SELECT count(*) FROM classrooms WHERE owner=? AND archived=0",
                [me.id],
                |r| r.get(0),
            )?;
            let info = settings(info)?;
            let id = db::create(
                con,
                me.id,
                &info,
                info.theme.unwrap_or(count % COLORS.len()),
                &new_code(con)?,
                false,
            )?;
            Ok(ResponseData::id(id, "Kelas dibuat"))
        }
        Command::PreviewJoin { code } => {
            let (id, info, teacher) = join_target(con, me, &code)?;
            Ok(ResponseData {
                id,
                value: Class {
                    info,
                    ..Default::default()
                }
                .title(false),
                message: teacher,
                ..Default::default()
            })
        }
        Command::Join { code } => {
            allow(!me.teacher())?;
            let (id, _, _) = join_target(con, me, &code)?;
            join(con, me, id)
        }
        Command::Accept { token } => {
            let id:Id=con.query_row("SELECT i.classroom FROM invites i JOIN classrooms c ON c.id=i.classroom JOIN users u ON u.id=c.owner
                WHERE i.token=? AND i.role=? AND i.login=? AND i.expires>? AND c.archived=0 AND u.demo=?",
                params![hash(&token),format!("{:?}",me.role),me.login,now(),me.demo],|r|r.get(0))
                .optional()?.ok_or_else(||Problem::invalid("Undangan tidak berlaku atau akun tidak sesuai."))?;
            con.execute("DELETE FROM invites WHERE token=?", [hash(&token)])?;
            join(con, me, id)
        }
        Command::Class { class, action } => {
            // Mutations need only the current student's work, except for the
            // private server-side similarity comparison on submission.
            let mut c = db::load(con, class, Some(me))?;
            if let Edit::Delete { name } = action {
                allow(c.owner == me.id && !c.archived)?;
                ensure(c.info.name == name, "Nama kelas tidak sesuai.")?;
                con.execute("DELETE FROM classrooms WHERE id=?", [class])?;
                return Ok(ResponseData::message("Kelas dihapus"));
            }
            if let Edit::Leave { successor } = action {
                if c.owner == me.id {
                    let next = successor.ok_or_else(|| {
                        Problem::invalid("Pilih guru pendamping sebagai pemilik baru.")
                    })?;
                    allow(!c.archived && next != me.id && c.teachers().any(|p| p.id == next))?;
                    con.execute(
                        "UPDATE classrooms SET owner=? WHERE id=?",
                        params![next, class],
                    )?;
                    c.owner = next;
                    notify(
                        con,
                        next,
                        Some(class),
                        &format!("Anda kini pemilik kelas {}", c.title(false)),
                        &c.href(""),
                        Category::Update,
                        None,
                    )?;
                } else {
                    allow(successor.is_none())?;
                }
                remove_member(con, &mut c, me.id)?;
                db::save(con, &c)?;
                return Ok(ResponseData::message("Anda telah keluar dari kelas"));
            }
            if let Edit::Archive(value) = action {
                allow(c.owner == me.id)?;
                con.execute(
                    "UPDATE classrooms SET archived=? WHERE id=?",
                    params![value, class],
                )?;
                return Ok(ResponseData::id(
                    class,
                    if value {
                        "Kelas diarsipkan"
                    } else {
                        "Kelas dipulihkan"
                    },
                ));
            }
            ensure(!c.archived, "Kelas yang diarsipkan hanya dapat dibaca.")?;
            let result = edit(con, &mut c, me, action)?;
            db::save(con, &c)?;
            Ok(result)
        }
    }
}

fn join_target(con: &Connection, me: &Person, code: &str) -> Result<(Id, Settings, String)> {
    ensure(
        (5..=8).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_alphanumeric()),
        "Kode terdiri dari 5 hingga 8 huruf atau angka, tanpa spasi.",
    )?;
    let (id, info, teacher): (Id, String, String) = con
        .query_row(
            "SELECT c.id,c.info,u.name FROM classrooms c JOIN users u ON c.owner=u.id
        WHERE code=? AND u.demo=? AND archived=0 AND json_extract(c.info,'$.join')=1",
            params![code, me.demo],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?
        .ok_or_else(|| Problem::invalid("Kode kelas tidak ditemukan"))?;
    Ok((id, parse(&info)?, teacher))
}

fn join(con: &Connection, me: &Person, id: Id) -> Result<ResponseData> {
    let added = con.execute("INSERT OR IGNORE INTO members VALUES(?,?)", [id, me.id])?;
    if added > 0 {
        let owner = con.query_row("SELECT owner FROM classrooms WHERE id=?", [id], |r| {
            r.get(0)
        })?;
        notify(
            con,
            owner,
            Some(id),
            &format!("{} bergabung ke kelas Anda", me.name),
            &format!("/dashboard/kelas/{id}/orang"),
            Category::Update,
            None,
        )?;
    }
    Ok(ResponseData::id(
        id,
        if added > 0 {
            "Berhasil bergabung ke kelas"
        } else {
            "Anda sudah terdaftar di kelas ini"
        },
    ))
}

fn invite(
    con: &Connection,
    c: &Class,
    me: &Person,
    role: Role,
    login: &str,
) -> Result<ResponseData> {
    allow(me.teacher() && (role == Role::Siswa || me.id == c.owner))?;
    let login = account::login_name(login)?;
    let existing = con
        .query_row(
            "SELECT * FROM users WHERE login=? AND demo=?",
            params![login, me.demo],
            db::person,
        )
        .optional()?;
    if let Some(p) = &existing {
        ensure(p.role == role, "Peran akun berbeda dari peran undangan.")?;
        ensure(
            !c.people.iter().any(|v| v.id == p.id),
            "Akun sudah menjadi anggota kelas.",
        )?;
    }
    let key = token();
    let href = format!("/dashboard/undangan/{key}");
    con.execute(
        "DELETE FROM invites WHERE classroom=? AND login=?",
        params![c.id, login],
    )?;
    con.execute(
        "INSERT INTO invites(token,classroom,login,role,expires) VALUES (?,?,?,?,?)",
        params![hash(&key), c.id, login, format!("{role:?}"), now() + 604800],
    )?;
    let title = format!("Undangan bergabung ke {} sebagai {role:?}", c.title(false));
    if let Some(p) = existing {
        notify(con, p.id, Some(c.id), &title, &href, Category::Invite, None)?;
    } else if !me.demo && notifications::enabled() && login.contains('@') {
        notifications::queue(con, &login, &title, &href)?;
    }
    Ok(ResponseData::value(
        href,
        "Tautan undangan berlaku selama 7 hari.",
    ))
}

/// Keep submitted work and grades for a later rejoin. Membership is the
/// authority for access to files, calendar events and class content.
fn remove_member(con: &Connection, c: &mut Class, user: Id) -> Result<()> {
    allow(user != c.owner)?;
    let member = c
        .people
        .iter()
        .find(|p| p.id == user)
        .ok_or_else(Problem::missing)?;
    con.execute(
        "DELETE FROM members WHERE classroom=? AND user_id=?",
        [c.id, user],
    )?;
    con.execute(
        "DELETE FROM invites WHERE classroom=? AND login=?",
        params![c.id, member.login],
    )?;
    con.execute(
        "DELETE FROM notices WHERE classroom=? AND user_id=?",
        [c.id, user],
    )?;
    for m in &mut c.materials {
        m.opens.remove(&user);
    }
    Ok(())
}

fn move_agenda(
    con: &Connection,
    c: &mut Class,
    item: AgendaItem,
    from: Timestamp,
    days: i32,
    order: Vec<u8>,
) -> Result<()> {
    // A drop changes either the date or the position within a day. The local
    // time of day stays fixed for all three supported Indonesian time zones.
    let at = from
        .checked_add(i64::from(days) * 86_400)
        .filter(|t| *t > 0 && chrono::DateTime::from_timestamp(*t, 0).is_some())
        .ok_or_else(|| Problem::invalid("Tanggal agenda tidak valid."))?;
    ensure(
        if days == 0 {
            order.len() <= 128 && order.last().is_some_and(|b| (1..255).contains(b))
        } else {
            order.is_empty()
        },
        "Urutan agenda tidak valid.",
    )?;
    match item {
        AgendaItem::Event(id) => {
            let event = c
                .events
                .iter_mut()
                .find(|e| e.id == id && e.at == from)
                .ok_or_else(Problem::conflict)?;
            event.at = at;
            event.calendar_order = order;
        }
        AgendaItem::Task(id) => {
            let i = c
                .tasks
                .iter()
                .position(|t| t.id == id && t.live() && t.due != 0 && t.due == from)
                .ok_or_else(Problem::conflict)?;
            let task = &mut c.tasks[i];
            task.calendar_order = order;
            if days != 0 {
                ensure(at > now(), "Tenggat tidak boleh di masa lalu.")?;
                task.due = at;
                task.updated = now();
                notifications::task_update(con, c, &c.tasks[i], false)?;
            }
        }
        AgendaItem::Material(id) => {
            let material = c
                .materials
                .iter_mut()
                .find(|m| m.id == id && m.agenda_time() == Some(from))
                .ok_or_else(Problem::conflict)?;
            material.calendar_order = order;
            if days != 0 {
                if material.live() {
                    material.calendar_at = Some(at);
                } else {
                    ensure(at > now(), "Pilih tanggal terbit yang akan datang.")?;
                    material.publish_at = at;
                }
            }
        }
    }
    Ok(())
}

fn edit(con: &Connection, c: &mut Class, me: &Person, action: Edit) -> Result<ResponseData> {
    use Edit::*;
    let owner = me.id == c.owner;
    let teacher = me.teacher();
    let mut result = ResponseData::message("Perubahan disimpan");
    match action {
        Settings(info) => {
            allow(owner)?;
            c.info = settings(info)?;
            c.color = c.info.theme.unwrap_or(c.color);
        }
        ResetCode => {
            allow(owner)?;
            c.code = new_code(con)?;
            result.message = "Kode kelas diperbarui".into();
        }
        Invite { role, login } => return invite(con, c, me, role, &login),
        Remove { mut people } => {
            allow(teacher)?;
            people.sort_unstable();
            people.dedup();
            ensure(!people.is_empty(), "Pilih anggota yang akan dikeluarkan.")?;
            for id in &people {
                let member = c
                    .people
                    .iter()
                    .find(|p| p.id == *id)
                    .ok_or_else(Problem::missing)?;
                allow(*id != me.id && *id != c.owner && (!member.teacher() || owner))?;
            }
            for id in &people {
                remove_member(con, c, *id)?;
            }
            result.message = format!("{} anggota dikeluarkan dari kelas", people.len());
        }
        Topic { id, name } => {
            allow(teacher)?;
            let name = required(&name, 100)?;
            ensure(
                !c.topics
                    .iter()
                    .any(|t| t.id != id && t.name.to_lowercase() == name.to_lowercase()),
                "Topik sudah ada.",
            )?;
            if id == 0 {
                result.id = next_id();
                c.topics.push(super::Topic {
                    id: result.id,
                    name,
                });
            } else {
                c.topics
                    .iter_mut()
                    .find(|t| t.id == id)
                    .ok_or_else(Problem::missing)?
                    .name = name;
            }
        }
        DeleteTopic { id } => {
            allow(teacher)?;
            db::delete(con, c.id, "topic", id)?;
            c.topics.retain(|t| t.id != id);
            for t in &mut c.tasks {
                if t.topic == id {
                    t.topic = 0;
                }
            }
            for m in &mut c.materials {
                if m.topic == id {
                    m.topic = 0;
                }
            }
        }
        MoveTopic { id, before } => {
            allow(teacher)?;
            if id != before {
                let i = c
                    .topics
                    .iter()
                    .position(|t| t.id == id)
                    .ok_or_else(Problem::missing)?;
                let item = c.topics.remove(i);
                let pos = c
                    .topics
                    .iter()
                    .position(|t| t.id == before)
                    .unwrap_or(c.topics.len());
                c.topics.insert(pos, item);
            }
        }
        Material {
            id,
            topic,
            title,
            file,
            state,
            at,
            download,
        } => {
            allow(teacher)?;
            ensure(
                topic == 0 || c.topics.iter().any(|t| t.id == topic),
                "Topik tidak ditemukan.",
            )?;
            let title = required(&title, 180)?;
            let i = if id == 0 {
                ensure(file.is_some(), "Pilih berkas untuk materi.")?;
                c.materials.push(super::Material {
                    id: next_id(),
                    author: me.id,
                    ..Default::default()
                });
                c.materials.len() - 1
            } else {
                c.materials
                    .iter()
                    .position(|m| m.id == id && m.deleted_at == 0)
                    .ok_or_else(Problem::missing)?
            };
            let m = &mut c.materials[i];
            if let Some(file) = file {
                m.files.push(files::check(con, c.id, me, file, &[])?);
                m.opens.clear();
            }
            let publish = !m.live() && state == Visibility::Published;
            if state != m.state || (state == Visibility::Scheduled && at != m.publish_at) {
                m.calendar_at = None;
                m.calendar_order.clear();
            }
            m.publish_at = match state {
                Visibility::Scheduled => {
                    ensure(at > now(), "Pilih tanggal dan jam yang akan datang.")?;
                    at
                }
                Visibility::Published => {
                    if publish {
                        now()
                    } else {
                        m.publish_at
                    }
                }
                Visibility::Draft => 0,
            };
            m.title = title;
            m.topic = topic;
            m.state = state;
            m.download = download;
            result.id = m.id;
            if publish {
                result.message = "Materi diterbitkan".into();
                notifications::material_update(con, c, &c.materials[i])?;
            }
        }
        MoveMaterial { id, topic, before } => {
            allow(teacher)?;
            ensure(
                topic == 0 || c.topics.iter().any(|t| t.id == topic),
                "Topik tidak ditemukan.",
            )?;
            if id != before {
                let i = c
                    .materials
                    .iter()
                    .position(|m| m.id == id)
                    .ok_or_else(Problem::missing)?;
                let mut item = c.materials.remove(i);
                item.topic = topic;
                let pos = c
                    .materials
                    .iter()
                    .position(|m| m.id == before && m.topic == topic)
                    .unwrap_or(c.materials.len());
                c.materials.insert(pos, item);
            }
        }
        DeleteMaterial { id, undo } => {
            allow(teacher)?;
            let item = c
                .materials
                .iter_mut()
                .find(|m| m.id == id)
                .ok_or_else(Problem::missing)?;
            if undo {
                ensure(
                    item.deleted_at != 0 && item.deleted_at + 10 >= now(),
                    "Waktu pemulihan sudah habis.",
                )?;
                item.deleted_at = 0;
            } else if item.deleted_at == 0 {
                item.deleted_at = now();
            }
            result.message = if undo {
                "Materi dipulihkan"
            } else {
                "Materi dihapus"
            }
            .into();
        }
        Open { id } => {
            allow(!teacher)?;
            let m = c
                .materials
                .iter_mut()
                .find(|m| m.id == id && m.live())
                .ok_or_else(Problem::missing)?;
            m.opens.insert(me.id, now());
        }
        MaterialNote { id, note } => {
            allow(teacher)?;
            let m = c
                .materials
                .iter_mut()
                .find(|m| m.id == id && m.deleted_at == 0)
                .ok_or_else(Problem::missing)?;
            ensure(note.file == m.file().key, "Versi dokumen telah berubah.")?;
            let saved = checked_note(note, me.id)?;
            m.notes.push(saved.clone());
            result.note = Some(Box::new(saved));
        }
        Post { id, body, files } => {
            allow(c.can_post(me))?;
            ensure(
                !body.trim().is_empty() || !files.is_empty(),
                "Isi pengumuman atau tambahkan lampiran.",
            )?;
            ensure(body.chars().count() <= 10000, "Pengumuman terlalu panjang.")?;
            let p = if id == 0 {
                c.posts.push(super::Post {
                    id: next_id(),
                    content: super::Comment {
                        id: next_id(),
                        author: me.id,
                        at: now(),
                        body: String::new(),
                    },
                    ..Default::default()
                });
                c.posts.last_mut().unwrap()
            } else {
                c.posts
                    .iter_mut()
                    .find(|p| p.id == id)
                    .ok_or_else(Problem::missing)?
            };
            allow(p.content.author == me.id || teacher)?;
            p.files = files::check_all(con, c.id, me, files, &p.files)?;
            p.content.body = body.trim().into();
            result.id = p.id;
            if id == 0 {
                for user in c.people.iter().filter(|p| p.id != me.id) {
                    notify(
                        con,
                        user.id,
                        Some(c.id),
                        &format!("{} memposting pengumuman di {}", me.display(), c.info.name),
                        &c.href(""),
                        Category::Update,
                        None,
                    )?;
                }
            }
            result.message = "Pengumuman disimpan".into();
        }
        Pin { id } => {
            allow(teacher)?;
            let p = c
                .posts
                .iter_mut()
                .find(|p| p.id == id)
                .ok_or_else(Problem::missing)?;
            p.pinned = !p.pinned;
        }
        DeletePost { id } => {
            allow(
                teacher
                    || c.posts
                        .iter()
                        .any(|p| p.id == id && p.content.author == me.id),
            )?;
            db::delete(con, c.id, "post", id)?;
            c.posts.retain(|p| p.id != id);
            result.message = "Pengumuman dihapus".into();
        }
        Comment { thread, body } => {
            let comment = super::Comment {
                id: next_id(),
                author: me.id,
                at: now(),
                body: required(&body, 3000)?,
            };
            match thread {
                Thread::Post(id) => {
                    allow(c.can_comment(me))?;
                    let p = c
                        .posts
                        .iter_mut()
                        .find(|p| p.id == id)
                        .ok_or_else(Problem::missing)?;
                    p.comments.push(comment);
                    let author = p.content.author;
                    if author != me.id {
                        notify(
                            con,
                            author,
                            Some(c.id),
                            &format!("{} mengomentari pengumuman Anda", me.display()),
                            &c.href(""),
                            Category::Update,
                            None,
                        )?;
                    }
                }
                Thread::Task(id) => {
                    allow(c.can_comment(me))?;
                    let t = c
                        .tasks
                        .iter_mut()
                        .find(|t| t.live() && t.id == id && (teacher || t.assigned(me.id)))
                        .ok_or_else(Problem::missing)?;
                    t.comments.push(comment);
                }
                Thread::Private { task, student } => {
                    allow((teacher || student == me.id) && c.students().any(|p| p.id == student))?;
                    let t = c
                        .tasks
                        .iter_mut()
                        .find(|t| t.id == task && t.live() && t.assigned(student))
                        .ok_or_else(Problem::missing)?;
                    t.works.entry(student).or_default().messages.push(comment);
                    let title = format!("Komentar pribadi dari {} · {}", me.display(), t.title);
                    if teacher {
                        notify(
                            con,
                            student,
                            Some(c.id),
                            &title,
                            &format!("/dashboard/tugas/{}/{task}", c.id),
                            Category::Private,
                            None,
                        )?;
                    } else {
                        for p in c.teachers() {
                            notify(
                                con,
                                p.id,
                                Some(c.id),
                                &title,
                                &c.href(&format!("tugas/{task}/{student}")),
                                Category::Private,
                                None,
                            )?;
                        }
                    }
                }
            }
            result.comments = thread.messages(c).cloned();
            result.message = "Komentar dikirim".into();
        }
        DeleteComment { thread, comment } => {
            let private = matches!(thread, Thread::Private { .. });
            match thread {
                Thread::Post(_) => {}
                Thread::Task(id) => allow(
                    c.task(id)
                        .is_some_and(|t| t.live() && (teacher || t.assigned(me.id))),
                )?,
                Thread::Private { task, student } => {
                    allow(
                        (teacher || student == me.id)
                            && c.students().any(|s| s.id == student)
                            && c.task(task)
                                .is_some_and(|t| t.live() && t.assigned(student)),
                    )?;
                }
            }
            let list = thread.messages(c).ok_or_else(Problem::missing)?;
            let index = list
                .iter()
                .position(|v| v.id == comment)
                .ok_or_else(Problem::missing)?;
            allow(list[index].author == me.id || (teacher && !private))?;
            let removed = list.remove(index);
            result.comments = Some(list.clone());
            if let Thread::Private { task, student } = thread {
                let work = c
                    .tasks
                    .iter_mut()
                    .find(|t| t.id == task)
                    .and_then(|t| t.works.get_mut(&student))
                    .ok_or_else(Problem::missing)?;
                if work.revision
                    && (work.grade.revision_message == comment
                        || (work.grade.revision_message == 0
                            && comment < 0
                            && removed.body
                                == format!("Minta revisi · {}", work.grade.feedback.trim())))
                {
                    work.grade.feedback.clear();
                    work.grade.revision_message = 0;
                    work.grade.feedback_author = 0;
                }
            }
            result.message = "Komentar dihapus".into();
        }
        DeleteNote { target, comment } => {
            allow(teacher)?;
            let notes = match target {
                NoteTarget::Material(id) => {
                    let item = c
                        .materials
                        .iter_mut()
                        .find(|m| m.id == id && m.deleted_at == 0)
                        .ok_or_else(Problem::missing)?;
                    let key = item.file().key.clone();
                    allow(
                        item.notes
                            .iter()
                            .any(|n| n.comment.id == comment && n.file == key),
                    )?;
                    &mut item.notes
                }
                NoteTarget::Grade {
                    task,
                    student,
                    version,
                } => {
                    let work = graded_work(c, task, student, version)?;
                    &mut work.grade.notes
                }
            };
            let index = notes
                .iter()
                .position(|n| n.comment.id == comment)
                .ok_or_else(Problem::missing)?;
            allow(notes[index].comment.author == me.id)?;
            notes.remove(index);
            result.message = "Komentar pada dokumen dihapus".into();
        }
        DeleteFeedback {
            task,
            student,
            version,
        } => {
            allow(teacher)?;
            let author = c.task(task).ok_or_else(Problem::missing)?.author;
            let work = graded_work(c, task, student, version)?;
            allow(
                work.grade.feedback_author == me.id
                    || (work.grade.feedback_author == 0 && author == me.id),
            )?;
            work.grade.feedback.clear();
            work.grade.feedback_author = 0;
            result.message = "Komentar pribadi dihapus".into();
        }
        Event {
            title,
            at,
            teachers_only,
        } => {
            allow(teacher)?;
            ensure(at > 0, "Pilih tanggal dan jam.")?;
            c.events.push(super::Event {
                id: next_id(),
                title: required(&title, 140)?,
                at,
                teachers_only,
                author: me.id,
                ..Default::default()
            });
        }
        MoveAgenda {
            item,
            from,
            days,
            order,
        } => {
            allow(owner && teacher)?;
            move_agenda(con, c, item, from, days, order)?;
            result.message = if days == 0 {
                "Urutan agenda disimpan"
            } else {
                "Tanggal agenda diperbarui"
            }
            .into();
        }
        DeleteEvent { id } => {
            allow(teacher)?;
            db::delete(con, c.id, "event", id)?;
            c.events.retain(|e| e.id != id);
        }
        SaveTask { task, mode } => return tasks::save(con, c, me, *task, mode),
        DiscardEdit { id } => {
            allow(teacher)?;
            con.execute(
                "DELETE FROM task_edits WHERE classroom=? AND user_id=? AND task=?",
                [c.id, me.id, id],
            )?;
            result.message = "Perubahan dibuang".into();
        }
        DeleteTask { id, undo } => {
            allow(teacher)?;
            c.tasks
                .iter_mut()
                .find(|t| t.id == id)
                .ok_or_else(Problem::missing)?
                .deleted = !undo;
            result.message = if undo {
                "Tugas dipulihkan"
            } else {
                "Tugas dihapus"
            }
            .into();
        }
        Submit { id, files, mode } => return tasks::submit(con, c, me, id, files, mode),
        Grade {
            task,
            student,
            version,
            grade,
            mode,
        } => return tasks::grade(con, c, me, task, student, version, grade, mode),
        Remind { task, student } => {
            allow(teacher && c.students().any(|p| p.id == student))?;
            let t = c
                .task(task)
                .filter(|t| t.live() && t.assigned(student) && !t.work(student).handed_in())
                .ok_or_else(Problem::missing)?;
            notify(
                con,
                student,
                Some(c.id),
                &format!("Pengingat dari {} · {}", me.display(), t.title),
                &format!("/dashboard/tugas/{}/{task}", c.id),
                Category::Reminder,
                None,
            )?;
            result.message = "Pengingat dikirim".into();
        }
        Archive(_) | Leave { .. } | Delete { .. } => unreachable!(),
    }
    Ok(result)
}

fn graded_work(c: &mut Class, task: Id, student: Id, version: usize) -> Result<&mut Work> {
    allow(c.students().any(|s| s.id == student))?;
    let work = c
        .tasks
        .iter_mut()
        .find(|t| t.id == task && t.live() && t.assigned(student))
        .and_then(|t| t.works.get_mut(&student))
        .ok_or_else(Problem::missing)?;
    if work.versions.len() != version {
        return Err(Problem::conflict());
    }
    Ok(work)
}

pub fn checked_note(note: Note, author: Id) -> Result<Note> {
    Ok(Note {
        file: note.file,
        page: note.page,
        quote: required(&note.quote, 500)?,
        offset: note.offset,
        comment: Comment {
            id: next_id(),
            author,
            body: required(&note.comment.body, 1200)?,
            at: now(),
        },
    })
}
