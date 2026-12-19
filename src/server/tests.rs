//! Exercise the same transaction and per-user projections as the HTTP handlers.
use super::*;

const TEACHER: Id = 1;
const LEARNER: Id = 2;
const OTHER: Id = 3;
const ASSISTANT: Id = 4;
const CLASS: Id = 1;

struct Room(Connection);

impl Room {
    fn new() -> Result<Self> {
        let db = Connection::open_in_memory()?;
        db.execute_batch(include_str!("schema.sql"))?;
        for (id, name, role) in [
            (TEACHER, "Nia", "Guru"),
            (LEARNER, "Adi", "Siswa"),
            (OTHER, "Lina", "Siswa"),
            (ASSISTANT, "Yusuf", "Guru"),
        ] {
            db.execute(
                "INSERT INTO users(id,login,name,role,changed) VALUES(?,?,?,?,?)",
                params![id, format!("u{id}@example.org"), name, role, now()],
            )?;
        }
        let info = Settings {
            name: "Bahasa Indonesia".into(),
            section: "X-A".into(),
            ..Default::default()
        };
        let id = db::create(&db, TEACHER, &info, 1, "laut123", false)?;
        assert_eq!(id, CLASS);
        db.execute("INSERT INTO members VALUES(?,?)", params![id, LEARNER])?;
        Ok(Self(db))
    }

    fn person(&self, id: Id) -> Result<Person> {
        Ok(self
            .0
            .query_row("SELECT * FROM users WHERE id=?", [id], db::person)?)
    }
    fn view(&self, id: Id) -> Result<Workspace> {
        db::workspace(&self.0, self.person(id)?, "")
    }
    fn class(&self, id: Id) -> Result<Class> {
        self.view(id)?
            .classes
            .into_iter()
            .find(|c| c.id == CLASS)
            .ok_or_else(Problem::missing)
    }
    fn act(&self, id: Id, command: Command) -> Result<ResponseData> {
        let me = self.person(id)?;
        let tx = self.0.unchecked_transaction()?;
        let reply = classroom::apply(&tx, &me, command)?;
        tx.commit()?;
        Ok(reply)
    }
    fn edit(&self, id: Id, action: Edit) -> Result<ResponseData> {
        self.act(
            id,
            Command::Class {
                class: CLASS,
                action,
            },
        )
    }
    fn join(&self, id: Id) -> Result<ResponseData> {
        self.act(
            id,
            Command::Join {
                code: "LAUT123".into(),
            },
        )
    }
    fn file(&self, id: Id, body: &str) -> Result<Attachment> {
        let attachment = Attachment {
            key: token(),
            name: "jawaban.txt".into(),
            size: body.len() as u64,
            uploaded: now(),
            ..Default::default()
        };
        let doc = Document {
            pages: vec![body.to_string()],
            start: 0,
        };
        files::save_file(&self.0, id, Some(CLASS), &attachment, Some(doc), hash(body))?;
        // This in-memory fixture stands in for a successful upload and scan.
        if id == LEARNER || id == OTHER {
            answers::record(&self.0, &attachment.key, &hash(body))?;
        }
        Ok(attachment)
    }
    fn can_access(&self, id: Id, f: &Attachment, download: bool) -> bool {
        files::access(
            &self.0,
            &f.key,
            &self.person(id).unwrap(),
            if download {
                files::Access::Download
            } else {
                files::Access::Preview
            },
        )
        .is_ok()
    }
    fn save(&self, task: Task, mode: SaveMode) -> Result<Id> {
        Ok(self
            .edit(
                TEACHER,
                Edit::SaveTask {
                    task: Box::new(task),
                    mode,
                },
            )?
            .id)
    }
    fn submit(
        &self,
        student: Id,
        id: Id,
        files: Vec<Attachment>,
        mode: SubmitMode,
    ) -> Result<ResponseData> {
        self.edit(student, Edit::Submit { id, files, mode })
    }
    fn grade(
        &self,
        task: Id,
        version: usize,
        grade: Grade,
        mode: GradeMode,
    ) -> Result<ResponseData> {
        self.edit(
            TEACHER,
            Edit::Grade {
                task,
                student: LEARNER,
                version,
                grade,
                mode,
            },
        )
    }
}

fn task() -> Task {
    Task {
        title: "Tulis ringkasan".into(),
        points: 100,
        due: now() + 86400,
        similarity: true,
        ..Default::default()
    }
}

fn activity(title: &str, teachers_only: bool) -> Edit {
    Edit::Event {
        title: title.to_owned(),
        at: now() + 3600,
        teachers_only,
    }
}

#[test]
fn sidebar_order_is_individual_and_validates_visible_memberships() -> Result<()> {
    let r = Room::new()?;
    let second = db::create(&r.0, TEACHER, &Settings::default(), 2, "laut456", false)?;
    r.0.execute("INSERT INTO members VALUES(?,?)", params![second, LEARNER])?;
    account::save_sidebar(&r.0, LEARNER, vec![second, CLASS])?;
    assert_eq!(r.view(LEARNER)?.prefs.sidebar_order, vec![second, CLASS]);
    assert!(r.view(TEACHER)?.prefs.sidebar_order.is_empty());
    for order in [vec![second, second], vec![CLASS, 999], vec![CLASS]] {
        assert!(account::save_sidebar(&r.0, LEARNER, order).is_err());
    }
    assert!(account::save_sidebar(&r.0, OTHER, vec![CLASS]).is_err());
    assert_eq!(r.view(LEARNER)?.prefs.sidebar_order, vec![second, CLASS]);
    r.edit(
        TEACHER,
        Edit::Remove {
            people: vec![LEARNER],
        },
    )?;
    assert_eq!(r.view(LEARNER)?.prefs.sidebar_order, vec![second]);
    Ok(())
}

#[test]
fn only_the_current_owner_can_move_every_kind_of_calendar_card() -> Result<()> {
    let r = Room::new()?;
    r.0.execute("INSERT INTO members VALUES(?,?)", params![CLASS, ASSISTANT])?;
    r.edit(ASSISTANT, activity("Latihan bersama", false))?;
    let assignment = task();
    let due = assignment.due;
    let task_id = r.save(assignment, SaveMode::Publish)?;
    let scheduled = now() + 7200;
    let lesson = r
        .edit(
            TEACHER,
            Edit::Material {
                id: 0,
                topic: 0,
                title: "Pendahuluan".into(),
                file: Some(r.file(TEACHER, "Materi kelas")?),
                state: Visibility::Scheduled,
                at: scheduled,
                download: false,
            },
        )?
        .id;
    let event = r.class(TEACHER)?.events.remove(0);
    let change = |item, from, days| Edit::MoveAgenda {
        item,
        from,
        days,
        order: if days == 0 { vec![64] } else { Vec::new() },
    };
    for (item, from) in [
        (AgendaItem::Event(event.id), event.at),
        (AgendaItem::Task(task_id), due),
        (AgendaItem::Material(lesson), scheduled),
    ] {
        for person in [OTHER, LEARNER, ASSISTANT] {
            assert!(r.edit(person, change(item, from, 0)).is_err());
            assert!(r.edit(person, change(item, from, 1)).is_err());
        }
        r.edit(TEACHER, change(item, from, 0))?;
        r.edit(TEACHER, change(item, from, 2))?;
        assert!(
            r.edit(TEACHER, change(item, from, 1)).is_err(),
            "stale movement"
        );
    }
    let c = r.class(LEARNER)?;
    assert_eq!(c.events[0].at, event.at + 172800);
    assert_eq!(c.events[0].author, ASSISTANT);
    assert_eq!(c.task(task_id).unwrap().due, due + 172800);
    assert!(c.events[0].calendar_order.is_empty());
    assert!(c.materials.is_empty());
    assert_eq!(
        r.class(TEACHER)?.material(lesson).unwrap().publish_at,
        scheduled + 172800
    );
    assert!(r
        .edit(TEACHER, change(AgendaItem::Task(task_id), due + 172800, -5))
        .is_err());
    assert!(r
        .edit(
            TEACHER,
            change(AgendaItem::Material(lesson), scheduled + 172800, -5)
        )
        .is_err());
    let mut live = r.class(TEACHER)?;
    live.materials[0].state = Visibility::Published;
    live.materials[0].publish_at = now() - 86400;
    let original = live.materials[0].publish_at;
    db::save(&r.0, &live)?;
    r.edit(TEACHER, change(AgendaItem::Material(lesson), original, 4))?;
    let moved = r.class(LEARNER)?.materials.remove(0);
    assert!(moved.live());
    assert_eq!(moved.publish_at, original);
    assert_eq!(moved.agenda_time(), Some(original + 345600));
    r.edit(TEACHER, Edit::Archive(true))?;
    assert!(r
        .edit(
            TEACHER,
            change(AgendaItem::Event(event.id), event.at + 172800, 1)
        )
        .is_err());
    Ok(())
}

#[test]
fn calendar_only_includes_current_memberships_and_public_events() -> Result<()> {
    let r = Room::new()?;
    let baseline = r.view(LEARNER)?.revision;
    r.edit(TEACHER, activity("Rapat dewan guru", true))?;
    assert_eq!(r.view(LEARNER)?.revision, baseline);
    r.edit(TEACHER, activity("Diskusi cerita", false))?;
    assert_eq!(r.class(TEACHER)?.events.len(), 2);
    let student = r.view(LEARNER)?;
    assert_ne!(student.revision, baseline);
    let events = &student.class(CLASS).unwrap().events;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].title, "Diskusi cerita");
    assert_eq!(student.person(events[0].author).name, "Nia");
    assert!(!json(&student)?.contains("Rapat dewan guru"));
    assert!(r
        .edit(LEARNER, Edit::DeleteEvent { id: events[0].id })
        .is_err());
    assert!(r.edit(LEARNER, activity("Acara", false)).is_err());
    assert!(r.view(OTHER)?.classes.is_empty());
    assert!(r.edit(OTHER, activity("Acara", false)).is_err());
    let preview = r.act(
        OTHER,
        Command::PreviewJoin {
            code: "laut123".into(),
        },
    )?;
    assert_eq!(preview.value, "Bahasa Indonesia · X-A");
    assert!(r.view(OTHER)?.classes.is_empty());
    r.join(OTHER)?;
    assert_eq!(r.class(OTHER)?.events.len(), 1);
    r.edit(
        TEACHER,
        Edit::Remove {
            people: vec![OTHER],
        },
    )?;
    assert!(r.view(OTHER)?.classes.is_empty());
    assert!(!json(&r.view(OTHER)?)?.contains("Diskusi cerita"));
    Ok(())
}

#[test]
fn join_codes_respect_archives_rotation_membership_and_demo_isolation() -> Result<()> {
    let r = Room::new()?;
    assert!(r.join(ASSISTANT).is_err());
    r.0.execute("UPDATE users SET demo=1 WHERE id=?", [OTHER])?;
    assert!(r.join(OTHER).is_err());
    r.0.execute("UPDATE users SET demo=0 WHERE id=?", [OTHER])?;
    r.edit(TEACHER, Edit::Archive(true))?;
    assert_eq!(r.view(LEARNER)?.active().count(), 0);
    assert!(r.join(OTHER).is_err());
    assert!(r.edit(TEACHER, activity("Acara", false)).is_err());
    assert!(r.edit(LEARNER, Edit::Archive(false)).is_err());
    r.edit(TEACHER, Edit::Archive(false))?;
    let mut info = r.class(TEACHER)?.info;
    info.join = false;
    r.edit(TEACHER, Edit::Settings(info.clone()))?;
    assert!(r.class(LEARNER)?.code.is_empty());
    assert!(r.join(OTHER).is_err());
    info.join = true;
    r.edit(TEACHER, Edit::Settings(info))?;
    r.edit(TEACHER, Edit::ResetCode)?;
    assert!(r.join(OTHER).is_err());
    for _ in 0..2 {
        let code = r.class(TEACHER)?.code;
        assert_eq!(r.act(OTHER, Command::Join { code })?.id, CLASS);
    }
    assert_eq!(r.class(TEACHER)?.students().count(), 2);
    let delete = |name: &str| Edit::Delete { name: name.into() };
    assert!(r.edit(TEACHER, delete("Salah")).is_err());
    assert!(r.edit(LEARNER, delete("Bahasa Indonesia")).is_err());
    r.edit(TEACHER, delete("Bahasa Indonesia"))?;
    assert!(r.view(LEARNER)?.classes.is_empty());
    Ok(())
}

#[test]
fn invitations_are_recipient_specific_single_use_and_role_bound() -> Result<()> {
    let r = Room::new()?;
    let invite = |id, role| Edit::Invite {
        role,
        login: format!("u{id}@example.org"),
    };
    assert!(r.edit(TEACHER, invite(OTHER, Role::Guru)).is_err());
    let link = r.edit(TEACHER, invite(ASSISTANT, Role::Guru))?.value;
    let accept = || Command::Accept {
        token: link.rsplit('/').next().unwrap().into(),
    };
    assert!(r.act(OTHER, accept()).is_err());
    r.act(ASSISTANT, accept())?;
    assert!(r.act(ASSISTANT, accept()).is_err());
    assert_eq!(r.class(LEARNER)?.teachers().count(), 2);
    assert!(r.edit(ASSISTANT, Edit::ResetCode).is_err());
    assert!(r
        .edit(
            ASSISTANT,
            Edit::Remove {
                people: vec![LEARNER, TEACHER]
            }
        )
        .is_err());
    assert!(
        r.class(LEARNER).is_ok(),
        "failed bulk changes must roll back"
    );
    r.edit(ASSISTANT, activity("Belajar bersama", false))?;
    assert_eq!(r.class(LEARNER)?.events[0].author, ASSISTANT);
    Ok(())
}

#[test]
fn scheduled_content_is_published_once_to_eligible_students() -> Result<()> {
    let mut r = Room::new()?;
    r.join(OTHER)?;
    let mut essay = task();
    essay.targets = vec![LEARNER, LEARNER];
    let id = r.save(essay.clone(), SaveMode::Schedule(now() + 3600))?;
    let book = r.file(TEACHER, "Latihan menulis")?;
    r.edit(
        TEACHER,
        Edit::Material {
            id: 0,
            topic: 0,
            title: "Pengantar".into(),
            file: Some(book.clone()),
            state: Visibility::Scheduled,
            at: now() + 3600,
            download: false,
        },
    )?;
    assert!(r.class(LEARNER)?.tasks.is_empty());
    assert!(r.class(LEARNER)?.materials.is_empty());
    assert!(!r.can_access(LEARNER, &book, false));
    assert!(r.save(essay, SaveMode::Schedule(now() + 86401)).is_err());
    let mut c = db::load(&r.0, CLASS, None)?;
    c.tasks[0].publish_at = now() - 1;
    c.materials[0].publish_at = now() - 1;
    db::save(&r.0, &c)?;
    notifications::publish_due(&mut r.0)?;
    notifications::publish_due(&mut r.0)?;
    assert!(r.class(LEARNER)?.task(id).unwrap().live());
    assert!(r.class(OTHER)?.task(id).is_none());
    assert!(r.class(LEARNER)?.materials[0].live());
    assert_eq!(r.view(LEARNER)?.notices.len(), 2);
    assert_eq!(r.view(OTHER)?.notices.len(), 1);
    assert!(r.can_access(LEARNER, &book, false));
    assert!(!r.can_access(LEARNER, &book, true));
    assert!(r.submit(OTHER, id, vec![book], SubmitMode::Submit).is_err());
    notifications::reminders(&mut r.0)?;
    notifications::reminders(&mut r.0)?;
    assert_eq!(r.view(LEARNER)?.notices.len(), 3);
    assert_eq!(r.view(OTHER)?.notices.len(), 1);
    Ok(())
}

#[test]
fn old_material_versions_and_notes_stay_with_teachers() -> Result<()> {
    let r = Room::new()?;
    let original = r.file(TEACHER, "versi lama")?;
    let new = r.file(TEACHER, "versi baru")?;
    let save = |id, file| Edit::Material {
        id,
        topic: 0,
        title: "Buku".into(),
        file: Some(file),
        state: Visibility::Published,
        at: 0,
        download: true,
    };
    let id = r.edit(TEACHER, save(0, original.clone()))?.id;
    let note = Note {
        file: original.key.clone(),
        quote: "lama".into(),
        offset: Some(17),
        comment: Comment {
            body: "Catatan lama".into(),
            ..Default::default()
        },
        ..Default::default()
    };
    let saved = r.edit(
        TEACHER,
        Edit::MaterialNote {
            id,
            note: note.clone(),
        },
    )?;
    let saved = saved.note.unwrap();
    assert_eq!(saved.offset, Some(17));
    assert_eq!(saved.comment.author, TEACHER);
    r.edit(LEARNER, Edit::Open { id })?;
    assert_eq!(r.class(TEACHER)?.materials[0].opens.len(), 1);
    assert_eq!(r.class(LEARNER)?.materials[0].notes.len(), 1);
    assert_eq!(r.class(LEARNER)?.materials[0].notes[0].offset, Some(17));
    assert!(!r.can_access(OTHER, &original, false));
    r.edit(TEACHER, save(id, new.clone()))?;
    assert!(r.edit(TEACHER, Edit::MaterialNote { id, note }).is_err());
    let c = r.class(LEARNER)?;
    assert_eq!(c.materials[0].files, vec![new.clone()]);
    assert!(c.materials[0].notes.is_empty());
    assert!(!r.can_access(LEARNER, &original, false));
    assert!(r.can_access(LEARNER, &new, true));
    let t = r.class(TEACHER)?;
    assert_eq!(t.materials[0].files.len(), 2);
    assert!(t.materials[0].opens.is_empty());
    assert_eq!(t.materials[0].notes.len(), 1);
    r.edit(TEACHER, Edit::DeleteMaterial { id, undo: false })?;
    assert!(!r.can_access(LEARNER, &new, false));
    r.edit(TEACHER, Edit::DeleteMaterial { id, undo: true })?;
    assert!(r.can_access(LEARNER, &new, false));
    Ok(())
}

#[test]
fn editing_a_published_task_keeps_partial_changes_private() -> Result<()> {
    let r = Room::new()?;
    let mut draft = task();
    draft.instructions =
        r#"<p onclick="ignored">Tulisan <b>tebal</b></p><script>ignored</script>"#.into();
    let id = r.save(draft.clone(), SaveMode::Auto)?;
    assert!(r.class(LEARNER)?.task(id).is_none());
    draft.id = id;
    r.save(draft.clone(), SaveMode::Publish)?;
    let current = r.class(LEARNER)?;
    let published = current.task(id).unwrap();
    assert!(published.instructions.contains("<b>tebal</b>"));
    assert!(!published.instructions.contains("ignored"));
    draft.title = "Judul baru".into();
    r.save(draft.clone(), SaveMode::Auto)?;
    assert_eq!(r.class(TEACHER)?.edits[&id].title, draft.title);
    let c = r.class(LEARNER)?;
    assert_eq!(c.task(id).unwrap().title, published.title);
    assert!(c.edits.is_empty());
    r.save(draft.clone(), SaveMode::Publish)?;
    assert_eq!(r.class(LEARNER)?.task(id).unwrap().title, draft.title);
    assert!(r.class(TEACHER)?.edits.is_empty());
    Ok(())
}

#[test]
fn submissions_and_grading_are_private_and_bound_to_a_version() -> Result<()> {
    let r = Room::new()?;
    r.join(OTHER)?;
    let mut essay = task();
    essay.rubric = [40, 30, 30]
        .into_iter()
        .map(|max| Criterion {
            name: "Aspek".into(),
            max,
        })
        .collect();
    essay.points = 90;
    assert!(r.save(essay.clone(), SaveMode::Publish).is_err());
    essay.points = 100;
    let id = r.save(essay.clone(), SaveMode::Publish)?;
    let a = r.file(LEARNER, "ini tulisan milik saya sendiri")?;
    r.submit(LEARNER, id, vec![a.clone()], SubmitMode::Draft)?;
    assert!(!r.can_access(TEACHER, &a, false));
    assert!(r
        .class(TEACHER)?
        .task(id)
        .unwrap()
        .work(LEARNER)
        .files
        .is_empty());
    assert!(r
        .submit(OTHER, id, vec![a.clone()], SubmitMode::Submit)
        .is_err());
    r.submit(LEARNER, id, vec![a.clone()], SubmitMode::Submit)?;
    assert!(r.can_access(TEACHER, &a, false));
    assert!(!r.can_access(OTHER, &a, false));
    let reply = |body: &str| Edit::Comment {
        thread: Thread::Private {
            task: id,
            student: LEARNER,
        },
        body: body.into(),
    };
    r.edit(TEACHER, reply("Komentar rahasia"))?;
    assert!(r.edit(OTHER, reply("Lainnya")).is_err());
    assert!(!json(&r.view(OTHER)?)?.contains("Komentar rahasia"));
    assert!(r
        .class(LEARNER)?
        .people
        .iter()
        .all(|p| p.id == LEARNER || p.login.is_empty()));
    let b = r.file(OTHER, "ini tulisan milik saya sendiri")?;
    r.submit(OTHER, id, vec![b], SubmitMode::Submit)?;
    assert_eq!(
        r.class(TEACHER)?.task(id).unwrap().work(OTHER).similarity,
        Some(100)
    );
    assert_eq!(
        r.class(OTHER)?.task(id).unwrap().work(OTHER).similarity,
        None
    );
    essay.id = id;
    essay.points = 101;
    essay.rubric.clear();
    assert!(r.save(essay, SaveMode::Publish).is_err());
    let grade = Grade {
        score: Some(100),
        levels: vec![Some(40), Some(22), Some(22)],
        feedback: "Gunakan sumber primer".into(),
        ..Default::default()
    };
    r.grade(id, 1, grade.clone(), GradeMode::Draft)?;
    assert_eq!(
        r.class(TEACHER)?
            .task(id)
            .unwrap()
            .work(LEARNER)
            .grade
            .score,
        Some(84)
    );
    assert!(!json(&r.view(LEARNER)?)?.contains("Gunakan sumber primer"));
    assert_eq!(r.class(LEARNER)?.average(LEARNER), None);
    r.grade(id, 1, grade.clone(), GradeMode::Revise)?;
    let revised = r.class(LEARNER)?;
    assert!(revised.task(id).unwrap().work(LEARNER).revision);
    assert!(json(&revised)?.contains("Gunakan sumber primer"));
    r.submit(LEARNER, id, vec![a], SubmitMode::Submit)?;
    assert!(matches!(
        r.grade(id, 1, grade.clone(), GradeMode::Return),
        Err(Problem(StatusCode::CONFLICT, _))
    ));
    assert!(r.grade(id, 2, Grade::default(), GradeMode::Return).is_err());
    r.grade(id, 2, grade.clone(), GradeMode::Return)?;
    assert_eq!(r.class(LEARNER)?.average(LEARNER), Some(84.0));
    assert_eq!(
        r.class(LEARNER)?
            .task(id)
            .unwrap()
            .work(LEARNER)
            .versions
            .len(),
        2
    );
    assert!(r.grade(id, 2, grade, GradeMode::Draft).is_err());
    assert!(r.submit(LEARNER, id, vec![], SubmitMode::Withdraw).is_err());
    Ok(())
}

#[test]
fn withdrawal_and_late_submission_obey_deadlines() -> Result<()> {
    let r = Room::new()?;
    let id = r.save(task(), SaveMode::Publish)?;
    let file = r.file(LEARNER, "Perbaikan jawaban")?;
    r.submit(LEARNER, id, vec![file.clone()], SubmitMode::Submit)?;
    r.submit(LEARNER, id, vec![], SubmitMode::Withdraw)?;
    let mut c = db::load(&r.0, CLASS, None)?;
    assert!(!c.task(id).unwrap().work(LEARNER).handed_in());
    c.tasks[0].due = now() - 1;
    db::save(&r.0, &c)?;
    assert!(r
        .submit(LEARNER, id, vec![file.clone()], SubmitMode::Submit)
        .is_err());
    c.tasks[0].late = true;
    db::save(&r.0, &c)?;
    r.submit(LEARNER, id, vec![file], SubmitMode::Submit)?;
    let current = r.class(TEACHER)?;
    let work = current.task(id).unwrap().work(LEARNER);
    assert!(work.late);
    assert_eq!(work.versions.len(), 2);
    Ok(())
}

#[test]
fn theme_is_validated_persisted_and_shared_with_students() -> Result<()> {
    let r = Room::new()?;
    let mut settings = r.class(TEACHER)?.info;
    settings.theme = Some(COLORS.len());
    assert!(r.act(TEACHER, Command::Create(settings.clone())).is_err());
    assert!(r.edit(TEACHER, Edit::Settings(settings.clone())).is_err());
    assert_eq!(r.class(LEARNER)?.color, 1);
    settings.theme = Some(5);
    let id = r.act(TEACHER, Command::Create(settings.clone()))?.id;
    assert_eq!(r.view(TEACHER)?.class(id).unwrap().color, 5);
    assert!(r.edit(LEARNER, Edit::Settings(settings.clone())).is_err());
    r.edit(TEACHER, Edit::Settings(settings.clone()))?;
    assert_eq!(r.class(LEARNER)?.color, 5);
    settings.theme = None;
    settings.room = "Laboratorium".into();
    r.edit(TEACHER, Edit::Settings(settings))?;
    assert_eq!(r.class(LEARNER)?.color, 5);
    Ok(())
}

#[test]
fn class_owner_can_only_leave_by_transferring_to_a_current_teacher() -> Result<()> {
    let r = Room::new()?;
    let transfer = |successor| Edit::Leave { successor };
    for id in [None, Some(TEACHER), Some(ASSISTANT), Some(LEARNER)] {
        assert!(r.edit(TEACHER, transfer(id)).is_err());
        assert_eq!(r.class(LEARNER)?.owner, TEACHER);
    }
    r.0.execute("INSERT INTO members VALUES(?,?)", [CLASS, ASSISTANT])?;
    assert!(r.edit(ASSISTANT, transfer(Some(TEACHER))).is_err());
    assert!(r.edit(ASSISTANT, Edit::Archive(true)).is_err());
    assert!(r
        .edit(
            LEARNER,
            Edit::Remove {
                people: vec![ASSISTANT]
            }
        )
        .is_err());
    r.edit(TEACHER, Edit::Archive(true))?;
    assert!(r.edit(TEACHER, transfer(Some(ASSISTANT))).is_err());
    r.edit(LEARNER, transfer(None))?;
    assert!(r.view(LEARNER)?.classes.is_empty());
    r.edit(TEACHER, Edit::Archive(false))?;
    r.join(LEARNER)?;
    r.edit(TEACHER, transfer(Some(ASSISTANT)))?;
    assert!(r.view(TEACHER)?.classes.is_empty());
    assert_eq!(r.class(LEARNER)?.owner, ASSISTANT);
    assert_eq!(r.class(LEARNER)?.teachers().count(), 1);
    assert!(r.edit(TEACHER, Edit::ResetCode).is_err());
    r.edit(ASSISTANT, Edit::Archive(true))?;
    r.edit(ASSISTANT, Edit::Archive(false))?;
    Ok(())
}

#[test]
fn removal_and_leave_revoke_access_and_preserve_previous_submissions() -> Result<()> {
    let r = Room::new()?;
    r.join(OTHER)?;
    let book = r.file(TEACHER, "Makna puisi")?;
    r.edit(
        TEACHER,
        Edit::Material {
            id: 0,
            topic: 0,
            title: "Bacaan".into(),
            file: Some(book.clone()),
            state: Visibility::Published,
            at: 0,
            download: true,
        },
    )?;
    let id = r.save(task(), SaveMode::Publish)?;
    let file = r.file(LEARNER, "Bait pertama")?;
    r.submit(LEARNER, id, vec![file.clone()], SubmitMode::Submit)?;
    assert!(r.can_access(LEARNER, &book, true));
    r.edit(LEARNER, Edit::Leave { successor: None })?;
    assert!(!r.can_access(LEARNER, &book, false));
    assert!(!r.can_access(LEARNER, &file, false));
    assert!(!r.can_access(OTHER, &file, false));
    r.join(LEARNER)?;
    assert_eq!(
        r.class(LEARNER)?.task(id).unwrap().works[&LEARNER].versions[0].files[0].key,
        file.key
    );
    r.edit(
        TEACHER,
        Edit::Remove {
            people: vec![LEARNER, OTHER, LEARNER],
        },
    )?;
    assert_eq!(r.class(TEACHER)?.students().count(), 0);
    for student in [LEARNER, OTHER] {
        assert!(r.view(student)?.classes.is_empty());
        assert!(!r.can_access(student, &book, false));
    }
    r.0.execute("INSERT INTO members VALUES(?,?)", [CLASS, ASSISTANT])?;
    r.edit(
        TEACHER,
        Edit::Remove {
            people: vec![ASSISTANT],
        },
    )?;
    assert!(r.view(ASSISTANT)?.classes.is_empty());
    Ok(())
}
#[test]
fn answer_uploads_require_current_membership_size_and_matching_scan() -> Result<()> {
    let r = Room::new()?;
    let id = r.save(task(), SaveMode::Publish)?;
    let eligible = |who| answers::authorize(&r.0, &r.person(who)?, CLASS, id);
    eligible(LEARNER)?;
    assert!(eligible(TEACHER).is_err());
    assert!(eligible(OTHER).is_err());
    let mut f = r.file(LEARNER, "latihan")?;
    let submit = |file| r.submit(LEARNER, id, vec![file], SubmitMode::Draft);
    r.0.execute("DELETE FROM answer_scans WHERE file_key=?", [&f.key])?;
    assert!(submit(f.clone()).is_err());
    answers::record(&r.0, &f.key, &hash("berbeda"))?;
    assert!(submit(f.clone()).is_err());
    answers::record(&r.0, &f.key, &hash("latihan"))?;
    f.size = 1;
    r.0.execute(
        "UPDATE files SET size=? WHERE key=?",
        params![MAX_ANSWER_BYTES + 1, f.key],
    )?;
    assert!(submit(f.clone()).is_err());
    r.0.execute(
        "UPDATE files SET size=? WHERE key=?",
        params![MAX_ANSWER_BYTES, f.key],
    )?;
    submit(f)?;
    assert_eq!(
        r.class(LEARNER)?.task(id).unwrap().work(LEARNER).files[0].size,
        MAX_ANSWER_BYTES
    );
    r.edit(TEACHER, Edit::Archive(true))?;
    assert!(eligible(LEARNER).is_err());
    Ok(())
}

#[test]
fn public_comment_author_and_teacher_can_delete_but_private_messages_are_sender_only() -> Result<()>
{
    let r = Room::new()?;
    r.join(OTHER)?;
    let task = r.save(task(), SaveMode::Publish)?;
    r.edit(
        TEACHER,
        Edit::Post {
            id: 0,
            body: "Pengumuman".into(),
            files: vec![],
        },
    )?;
    let post = r.class(LEARNER)?.posts[0].id;
    let write = |who, thread| -> Result<Id> {
        let comments = r
            .edit(
                who,
                Edit::Comment {
                    thread,
                    body: "Komentar".into(),
                },
            )?
            .comments
            .unwrap();
        Ok(comments.last().unwrap().id)
    };
    let delete = |who, thread, comment| r.edit(who, Edit::DeleteComment { thread, comment });
    for thread in [Thread::Task(task), Thread::Post(post)] {
        let a = write(LEARNER, thread)?;
        let b = write(LEARNER, thread)?;
        assert_ne!(a, b);
        assert!(delete(OTHER, thread, a).is_err());
        assert_eq!(delete(LEARNER, thread, a)?.comments.unwrap()[0].id, b);
        assert!(delete(LEARNER, thread, a).is_err());
        assert!(delete(TEACHER, thread, b)?.comments.unwrap().is_empty());
    }
    let private = Thread::Private {
        task,
        student: LEARNER,
    };
    let question = write(LEARNER, private)?;
    let reply = write(TEACHER, private)?;
    assert!(delete(OTHER, private, question).is_err());
    assert!(delete(TEACHER, private, question).is_err());
    assert!(delete(LEARNER, private, reply).is_err());
    r.edit(TEACHER, Edit::Archive(true))?;
    assert!(delete(LEARNER, private, question).is_err());
    r.edit(TEACHER, Edit::Archive(false))?;
    delete(LEARNER, private, question)?;
    delete(TEACHER, private, reply)?;
    assert!(r
        .class(LEARNER)?
        .task(task)
        .unwrap()
        .work(LEARNER)
        .messages
        .is_empty());
    Ok(())
}

#[test]
fn older_identical_comments_keep_distinct_ids_across_deletes() -> Result<()> {
    let r = Room::new()?;
    let id = r.save(task(), SaveMode::Publish)?;
    let mut class = db::load(&r.0, CLASS, None)?;
    class.tasks[0].comments = vec![
        Comment {
            author: LEARNER,
            at: now(),
            body: "Izin bertanya".into(),
            id: 0
        };
        2
    ];
    db::save(&r.0, &class)?;
    let comments = r.class(LEARNER)?.task(id).unwrap().comments.clone();
    assert_ne!(comments[0].id, comments[1].id);
    r.edit(
        LEARNER,
        Edit::DeleteComment {
            thread: Thread::Task(id),
            comment: comments[0].id,
        },
    )?;
    assert_eq!(r.class(LEARNER)?.task(id).unwrap().comments[0], comments[1]);
    Ok(())
}

#[test]
fn private_feedback_and_annotation_deletion_preserve_the_score_and_other_authors() -> Result<()> {
    let r = Room::new()?;
    r.0.execute("INSERT INTO members VALUES(?,?)", [CLASS, ASSISTANT])?;
    let id = r.save(task(), SaveMode::Publish)?;
    let f = r.file(LEARNER, "Ringkasan")?;
    r.submit(LEARNER, id, vec![f.clone()], SubmitMode::Submit)?;
    let note = Note {
        file: f.key,
        quote: "Ringkasan".into(),
        comment: Comment {
            body: "Sertakan kutipan".into(),
            ..Default::default()
        },
        ..Default::default()
    };
    let grade = Grade {
        score: Some(90),
        feedback: "Periksa ejaan".into(),
        notes: vec![note],
        ..Default::default()
    };
    r.grade(id, 1, grade.clone(), GradeMode::Draft)?;
    let overwrite = Edit::Grade {
        task: id,
        student: LEARNER,
        version: 1,
        grade: Grade::default(),
        mode: GradeMode::Draft,
    };
    assert!(r.edit(ASSISTANT, overwrite).is_err());
    r.grade(id, 1, grade, GradeMode::Return)?;
    let comment = r
        .class(LEARNER)?
        .task(id)
        .unwrap()
        .work(LEARNER)
        .grade
        .notes[0]
        .comment
        .id;
    let remove = |who, version| {
        r.edit(
            who,
            Edit::DeleteNote {
                target: NoteTarget::Grade {
                    task: id,
                    student: LEARNER,
                    version,
                },
                comment,
            },
        )
    };
    let clear = |who| {
        r.edit(
            who,
            Edit::DeleteFeedback {
                task: id,
                student: LEARNER,
                version: 1,
            },
        )
    };
    for who in [ASSISTANT, LEARNER, OTHER] {
        assert!(remove(who, 1).is_err());
        assert!(clear(who).is_err());
    }
    assert!(remove(TEACHER, 2).is_err());
    remove(TEACHER, 1)?;
    clear(TEACHER)?;
    let c = r.class(LEARNER)?;
    let work = c.task(id).unwrap().work(LEARNER);
    assert_eq!(work.returned_score(), Some(90));
    assert!(work.grade.notes.is_empty() && work.grade.feedback.is_empty());
    Ok(())
}

#[test]
fn deleting_revision_message_also_removes_its_copy_in_feedback() -> Result<()> {
    let r = Room::new()?;
    let id = r.save(task(), SaveMode::Publish)?;
    let f = r.file(LEARNER, "Draf")?;
    r.submit(LEARNER, id, vec![f], SubmitMode::Submit)?;
    let grade = Grade {
        feedback: "Komentar revisi".into(),
        ..Default::default()
    };
    r.grade(id, 1, grade, GradeMode::Revise)?;
    let message = r.class(LEARNER)?.task(id).unwrap().work(LEARNER).messages[0].id;
    r.edit(
        TEACHER,
        Edit::DeleteComment {
            thread: Thread::Private {
                task: id,
                student: LEARNER,
            },
            comment: message,
        },
    )?;
    let c = r.class(LEARNER)?;
    assert!(c.task(id).unwrap().work(LEARNER).revision);
    assert!(!json(&c)?.contains("Komentar revisi"));
    Ok(())
}
