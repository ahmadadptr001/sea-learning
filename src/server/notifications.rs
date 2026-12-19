use super::*;
use lettre::{transport::smtp::authentication::Credentials, Message, SmtpTransport, Transport};

pub fn enabled() -> bool {
    public_origin().is_some()
        && ["LUMINA_SMTP_HOST", "LUMINA_SMTP_FROM"]
            .iter()
            .all(|k| std::env::var(k).is_ok_and(|v| !v.trim().is_empty()))
}

#[derive(Clone, Copy)]
pub enum Category {
    Update,
    Private,
    Reminder,
    Weekly,
    Invite,
}

pub fn notify(
    con: &Connection,
    user: Id,
    class: Option<Id>,
    title: &str,
    href: &str,
    category: Category,
    dedup: Option<&str>,
) -> Result<()> {
    let (login, demo, prefs): (String, bool, String) = con.query_row(
        "SELECT login,demo,prefs FROM users WHERE id=?",
        [user],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let p: Preferences = parse(&prefs)?;
    let send = match category {
        Category::Update => p.updates,
        Category::Private => p.private,
        Category::Reminder => p.reminders,
        Category::Weekly => p.weekly,
        Category::Invite => true,
    };
    if !send {
        return Ok(());
    }
    let n=con.execute("INSERT OR IGNORE INTO notices (user_id,classroom,title,href,created,dedup) VALUES(?,?,?,?,?,?)",
        params![user,class,title,href,now(),dedup])?;
    if n > 0 && enabled() && !demo && login.contains('@') {
        queue(con, &login, title, href)?;
    }
    Ok(())
}

pub fn queue(con: &Connection, login: &str, title: &str, href: &str) -> Result<()> {
    con.execute(
        "INSERT INTO mail(recipient,title,href) VALUES(?,?,?)",
        params![login, title, href],
    )?;
    Ok(())
}

pub fn task_update(con: &Connection, c: &Class, t: &Task, new: bool) -> Result<()> {
    let label = if new {
        "Tugas baru"
    } else {
        "Tugas diperbarui"
    };
    for p in c.students().filter(|p| t.assigned(p.id)) {
        notify(
            con,
            p.id,
            Some(c.id),
            &format!("{label} di {} · {}", c.info.name, t.title),
            &format!("/dashboard/tugas/{}/{}", c.id, t.id),
            Category::Update,
            None,
        )?;
    }
    Ok(())
}

pub fn material_update(con: &Connection, c: &Class, m: &Material) -> Result<()> {
    for p in c.students() {
        notify(
            con,
            p.id,
            Some(c.id),
            &format!("Materi baru di {} · {}", c.info.name, m.title),
            &c.href(&format!("materi/{}", m.id)),
            Category::Update,
            None,
        )?;
    }
    Ok(())
}

// A tick runs in the background and before a workspace read. This also catches
// publications missed while the local server was offline.
pub fn publish_due(con: &mut Connection) -> Result<()> {
    const DUE:&str="SELECT DISTINCT classroom FROM content JOIN classrooms c ON c.id=classroom WHERE c.archived=0 AND publish_at<=? AND publish_at IS NOT NULL";
    if !con.exists(DUE, [now()])? {
        return Ok(());
    }
    let tx = con.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let ids = tx
        .prepare(DUE)?
        .query_map([now()], |r| r.get::<_, Id>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for id in ids {
        let mut c = db::load(&tx, id, None)?;
        for i in 0..c.tasks.len() {
            let t = &mut c.tasks[i];
            if !t.deleted && t.state == Visibility::Scheduled && t.publish_at <= now() {
                t.state = Visibility::Published;
                task_update(&tx, &c, &c.tasks[i], true)?;
            }
        }
        for i in 0..c.materials.len() {
            let m = &mut c.materials[i];
            if m.deleted_at == 0 && m.state == Visibility::Scheduled && m.publish_at <= now() {
                m.state = Visibility::Published;
                material_update(&tx, &c, &c.materials[i])?;
            }
        }
        db::save(&tx, &c)?;
    }
    tx.commit()?;
    Ok(())
}

pub fn reminders(con: &mut Connection) -> Result<()> {
    let tx = con.transaction()?;
    let ids = tx
        .prepare("SELECT id FROM classrooms WHERE archived=0")?
        .query_map([], |r| r.get::<_, Id>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for id in ids {
        let c = db::load(&tx, id, None)?;
        for task in c
            .grades()
            .filter(|t| t.due > now() && t.due <= now() + 86400)
        {
            for p in c
                .students()
                .filter(|p| task.assigned(p.id) && !task.work(p.id).handed_in())
            {
                let key = format!("due/{}/{}/{}", id, task.id, task.due);
                notify(
                    &tx,
                    p.id,
                    Some(id),
                    &format!("Tenggat dalam 24 jam · {}", task.title),
                    &format!("/dashboard/tugas/{id}/{}", task.id),
                    Category::Reminder,
                    Some(&key),
                )?;
            }
        }
    }
    let users = tx
        .prepare("SELECT * FROM users WHERE json_extract(prefs,'$.weekly')=1")?
        .query_map([], db::person)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for user in users {
        use chrono::Datelike;
        let w = db::workspace(&tx, user, "")?;
        let date = local(now(), w.prefs.zone);
        if date.weekday() != chrono::Weekday::Mon
            || date.time() < chrono::NaiveTime::from_hms_opt(7, 0, 0).unwrap()
        {
            continue;
        }
        let key = format!("week/{}", date.date());
        let detail = if w.me.teacher() {
            "pekerjaan perlu dinilai"
        } else {
            "tugas belum selesai"
        };
        notify(
            &tx,
            w.me.id,
            None,
            &format!(
                "Ringkasan minggu ini · {} kelas, {} {detail}",
                w.active().count(),
                w.pending()
            ),
            "/dashboard/kalender",
            Category::Weekly,
            Some(&key),
        )?;
    }
    tx.commit()?;
    Ok(())
}

pub fn deliver(con: &Connection) -> Result<()> {
    if !enabled() {
        return Ok(());
    }
    let pending=con.prepare("SELECT id,recipient,title,href FROM mail WHERE retry<=? AND attempts<5 ORDER BY id LIMIT 20")?
        .query_map([now()],|r|Ok((r.get::<_,Id>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
    if pending.is_empty() {
        return Ok(());
    }
    let env = |name: &str| std::env::var(name).unwrap_or_default();
    let host = env("LUMINA_SMTP_HOST");
    let mut transport = SmtpTransport::starttls_relay(&host)
        .map_err(Problem::system)?
        .port(env("LUMINA_SMTP_PORT").parse().unwrap_or(587))
        .timeout(Some(Duration::from_secs(15)));
    if let Ok(name) = std::env::var("LUMINA_SMTP_USER") {
        transport = transport.credentials(Credentials::new(name, env("LUMINA_SMTP_PASSWORD")));
    }
    let sender = transport.build();
    for (id, to, title, href) in pending {
        let from = env("LUMINA_SMTP_FROM").parse().map_err(Problem::system)?;
        let body = format!(
            "{title}\n\nBuka Sea Learning\n{}{href}",
            public_origin().unwrap_or_default()
        );
        let msg = Message::builder()
            .from(from)
            .to(to.parse().map_err(Problem::system)?)
            .subject("Sea Learning")
            .body(body)
            .map_err(Problem::system)?;
        if sender.send(&msg).is_ok() {
            con.execute("DELETE FROM mail WHERE id=?", [id])?;
        } else {
            con.execute(
                "UPDATE mail SET attempts=attempts+1, retry=?+300*(attempts+1) WHERE id=?",
                [now(), id],
            )?;
        }
    }
    Ok(())
}
