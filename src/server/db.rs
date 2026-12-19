use super::*;

#[derive(Clone)]
pub struct Database {
    pub root: Arc<PathBuf>,
}

impl Database {
    pub fn open(root: PathBuf, seed: bool) -> Result<Self> {
        std::fs::create_dir_all(root.join("files"))?;
        let db = Self {
            root: Arc::new(root),
        };
        let mut con = db.connect()?;
        con.execute_batch(include_str!("schema.sql"))?;
        if seed {
            let tx = con.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            if !tx.exists("SELECT 1 FROM meta WHERE key='demo-v1'", [])? {
                demo::seed(&tx, &db)?;
                tx.execute("INSERT INTO meta VALUES('demo-v1','1')", [])?;
            }
            tx.commit()?;
        }
        Ok(db)
    }
    pub fn connect(&self) -> Result<Connection> {
        let con = Connection::open(self.root.join("lumina.sqlite3"))?;
        con.busy_timeout(Duration::from_secs(10))?;
        con.pragma_update(None, "foreign_keys", true)?;
        Ok(con)
    }
    pub async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let store = self.clone();
        tokio::task::spawn_blocking(move || work(&mut store.connect()?))
            .await
            .map_err(Problem::system)?
    }
    pub fn file(&self, key: &str) -> PathBuf {
        self.root.join("files").join(key)
    }
}

pub fn person(row: &rusqlite::Row<'_>) -> rusqlite::Result<Person> {
    let role: String = row.get("role")?;
    Ok(Person {
        id: row.get("id")?,
        name: row.get("name")?,
        login: row.get("login")?,
        role: if role == "Guru" {
            Role::Guru
        } else {
            Role::Siswa
        },
        demo: row.get("demo")?,
        photo: row.get("photo")?,
    })
}
pub fn user(db: &Connection, key: &str) -> Result<Person> {
    db.query_row(
        "SELECT u.* FROM users u JOIN sessions s ON u.id=s.user_id WHERE s.token=? AND s.expires>?",
        params![key, now()],
        person,
    )
    .optional()?
    .filter(|p| !p.demo || demo::enabled())
    .ok_or_else(Problem::login)
}

pub fn workspace(con: &Connection, me: Person, key: &str) -> Result<Workspace> {
    let (prefs, changed, mfa): (String, i64, bool) = con.query_row(
        "SELECT prefs,changed,mfa<>'' FROM users WHERE id=?",
        [me.id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let mut q=con.prepare("SELECT id,agent,created,token=?,expires FROM sessions WHERE user_id=? AND expires>? ORDER BY created DESC,id DESC")?;
    let mut devices = q
        .query_map(params![key, me.id, now()], |r| {
            Ok(Device {
                id: r.get(0)?,
                agent: r.get(1)?,
                since: r.get(2)?,
                current: r.get(3)?,
                expires: r.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if me.demo {
        devices.retain(|d| d.current);
    }
    let mut q = con.prepare(
        "SELECT id,title,href,created,seen FROM notices WHERE user_id=? ORDER BY id DESC LIMIT 100",
    )?;
    let notices = q
        .query_map([me.id], |r| {
            Ok(Notice {
                id: r.get(0)?,
                title: r.get(1)?,
                href: r.get(2)?,
                time: r.get(3)?,
                read: r.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut q = con.prepare("SELECT classroom FROM members WHERE user_id=? ORDER BY classroom")?;
    let mut classes = Vec::new();
    for id in q.query_map([me.id], |r| r.get(0))? {
        let mut c = load(con, id?, Some(&me))?;
        if me.teacher() {
            let mut q = con
                .prepare("SELECT task, payload FROM task_edits WHERE classroom=? AND user_id=?")?;
            let mut rows = q.query([c.id, me.id])?;
            while let Some(row) = rows.next()? {
                c.edits
                    .insert(row.get(0)?, parse(&row.get::<_, String>(1)?)?);
            }
        }
        classes.push(visible(c, &me));
    }
    let current = now();
    // Only fingerprint what this user may see. A clock tick by itself must
    // not cause every open view to be replaced while someone is reading it.
    let mut space = Workspace {
        me,
        prefs: parse(&prefs)?,
        now: current / 3600,
        changed,
        mfa,
        public_origin: public_origin(),
        mail_enabled: notifications::enabled(),
        devices,
        notices,
        classes,
        revision: String::new(),
    };
    space
        .prefs
        .sidebar_order
        .retain(|id| space.classes.iter().any(|c| c.id == *id));
    let overdue = space.tasks().filter(|(_, t)| t.overdue(current)).count();
    space.revision = hash(&json(&(&space, overdue))?);
    space.now = current;
    Ok(space)
}

pub fn load(con: &Connection, id: Id, viewer: Option<&Person>) -> Result<Class> {
    let (owner, code, info, color, archived): (Id, String, String, usize, bool) = con.query_row(
        "SELECT owner,code,info,color,archived FROM classrooms WHERE id=?",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
    )?;
    let mut q=con.prepare("SELECT u.* FROM members m JOIN users u ON u.id=m.user_id WHERE m.classroom=? ORDER BY u.id<>?, u.name COLLATE NOCASE")?;
    let people = q
        .query_map([id, owner], person)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if let Some(p) = viewer {
        allow(people.iter().any(|person| person.id == p.id))?;
    }
    let mut c = Class {
        id,
        owner,
        code,
        info: parse(&info)?,
        color,
        archived,
        people,
        ..Default::default()
    };
    let mut q =
        con.prepare("SELECT kind,payload FROM content WHERE classroom=? ORDER BY kind,position")?;
    let mut rows = q.query([id])?;
    while let Some(r) = rows.next()? {
        let body: String = r.get(1)?;
        match r.get::<_, String>(0)?.as_str() {
            "topic" => c.topics.push(parse(&body)?),
            "material" => c.materials.push(parse(&body)?),
            "task" => c.tasks.push(parse(&body)?),
            "post" => c.posts.push(parse(&body)?),
            "event" => c.events.push(parse(&body)?),
            _ => return Err(Problem::system("unknown content")),
        }
    }
    let student = viewer.filter(|p| !p.teacher()).map(|p| p.id);
    let mut q = con.prepare(
        "SELECT task,student,payload FROM work WHERE classroom=?1 AND (?2 IS NULL OR student=?2)",
    )?;
    let mut rows = q.query(params![id, student])?;
    while let Some(r) = rows.next()? {
        let task: Id = r.get(0)?;
        if let Some(t) = c.tasks.iter_mut().find(|t| t.id == task) {
            t.works.insert(r.get(1)?, parse(&r.get::<_, String>(2)?)?);
        }
    }
    // Older SQLite records contain no comment ID. Reserve negative IDs for
    // them so duplicate comments from the same second remain distinguishable.
    // The next transaction persists those IDs with the retained messages.
    fn assign_ids<'a>(items: impl Iterator<Item = &'a mut Comment>) {
        for (index, item) in items.enumerate() {
            if item.id == 0 {
                item.id = -(index as Id) - 1;
            }
        }
    }
    for post in &mut c.posts {
        assign_ids(post.comments.iter_mut());
    }
    for material in &mut c.materials {
        assign_ids(material.notes.iter_mut().map(|n| &mut n.comment));
    }
    for task in &mut c.tasks {
        assign_ids(task.comments.iter_mut());
        for work in task.works.values_mut() {
            assign_ids(work.messages.iter_mut());
            assign_ids(work.grade.notes.iter_mut().map(|n| &mut n.comment));
        }
    }
    Ok(c)
}

/// Build the projection before serialization. Hiding a UI control alone cannot
/// protect unreleased grades, private messages, or a student's own drafts.
pub fn visible(mut c: Class, me: &Person) -> Class {
    c.materials.retain(|m| m.deleted_at == 0);
    if me.teacher() {
        for task in &mut c.tasks {
            task.works
                .retain(|id, _| c.people.iter().any(|p| p.id == *id && !p.teacher()));
            for w in task.works.values_mut() {
                if !w.handed_in() {
                    w.files.clear();
                }
            }
        }
    } else {
        c.materials.retain(Material::live);
        for m in &mut c.materials {
            m.opens.clear();
            if let Some(current) = m.files.last() {
                m.notes.retain(|note| note.file == current.key);
            }
            if m.files.len() > 1 {
                m.files.drain(..m.files.len() - 1);
            }
        }
        c.tasks.retain(|t| t.live() && t.assigned(me.id));
        for task in &mut c.tasks {
            task.targets.clear();
            task.works.retain(|id, _| *id == me.id);
            if let Some(w) = task.works.get_mut(&me.id) {
                w.similarity = None;
                if !w.returned && !w.revision {
                    w.grade = Grade::default();
                }
            }
        }
        for p in &mut c.people {
            if p.id != me.id {
                p.login.clear();
            }
        }
        c.events.retain(|e| !e.teachers_only);
        if !c.info.join {
            c.code.clear();
        }
    }
    c
}

pub fn create(
    con: &Connection,
    owner: Id,
    info: &Settings,
    color: usize,
    code: &str,
    archived: bool,
) -> Result<Id> {
    con.execute(
        "INSERT INTO classrooms(owner,info,color,code,archived) VALUES(?,?,?,?,?)",
        params![owner, json(info)?, color, code, archived],
    )?;
    let id = con.last_insert_rowid();
    con.execute("INSERT INTO members VALUES(?,?)", [id, owner])?;
    Ok(id)
}

fn store<T: Serialize>(
    con: &Connection,
    class: Id,
    kind: &str,
    id: Id,
    position: usize,
    item: &T,
    due: Option<Timestamp>,
) -> Result<()> {
    con.execute("INSERT INTO content (classroom,kind,id,position,payload,publish_at) VALUES(?,?,?,?,?,?)
      ON CONFLICT(classroom,kind,id) DO UPDATE SET position=excluded.position,payload=excluded.payload,publish_at=excluded.publish_at
      WHERE position<>excluded.position OR payload<>excluded.payload OR publish_at IS NOT excluded.publish_at",
        params![class,kind,id,position,json(item)?,due])?;
    Ok(())
}
pub fn save(con: &Connection, c: &Class) -> Result<()> {
    con.execute(
        "UPDATE classrooms SET code=?, info=?, color=?, archived=? WHERE id=?",
        params![c.code, json(&c.info)?, c.color, c.archived, c.id],
    )?;
    for (i, item) in c.topics.iter().enumerate() {
        store(con, c.id, "topic", item.id, i, item, None)?;
    }
    for (i, item) in c.materials.iter().enumerate() {
        store(
            con,
            c.id,
            "material",
            item.id,
            i,
            item,
            (item.state == Visibility::Scheduled && item.deleted_at == 0)
                .then_some(item.publish_at),
        )?;
    }
    for (i, item) in c.tasks.iter().enumerate() {
        let mut task = item.clone();
        task.works.clear();
        store(
            con,
            c.id,
            "task",
            item.id,
            i,
            &task,
            (task.state == Visibility::Scheduled && !task.deleted).then_some(task.publish_at),
        )?;
        for (student, w) in &item.works {
            save_work(con, c.id, item.id, *student, w)?;
        }
    }
    for (i, item) in c.posts.iter().enumerate() {
        store(con, c.id, "post", item.id, i, item, None)?;
    }
    for (i, item) in c.events.iter().enumerate() {
        store(con, c.id, "event", item.id, i, item, None)?;
    }
    Ok(())
}
pub fn save_work(con: &Connection, class: Id, task: Id, student: Id, w: &Work) -> Result<()> {
    con.execute(
        "INSERT INTO work VALUES(?,?,?,?) ON CONFLICT(classroom,task,student)
       DO UPDATE SET payload=excluded.payload WHERE payload<>excluded.payload",
        params![class, task, student, json(w)?],
    )?;
    Ok(())
}
pub fn delete(con: &Connection, class: Id, kind: &str, id: Id) -> Result<()> {
    con.execute(
        "DELETE FROM content WHERE classroom=? AND kind=? AND id=?",
        params![class, kind, id],
    )?;
    Ok(())
}
