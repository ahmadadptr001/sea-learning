use crate::{api, components::*, model::*};
use leptos::{ev, prelude::*, task::spawn_local};

#[derive(Clone, Copy)]
struct Selection {
    ui: Ui,
    class: Id,
    task: Id,
    active: RwSignal<Id>,
    requested: RwSignal<Option<Id>>,
    writer: RwSignal<Option<Autosave<GradeMode>>>,
}
impl Selection {
    fn href(self, id: Id) -> String {
        format!("/dashboard/kelas/{}/tugas/{}/{id}", self.class, self.task)
    }
    fn change(self, id: Id) {
        self.requested.set(None);
        self.active.set(id);
        if let Ok(history) = window().history() {
            let _ = history.replace_state_with_url(
                &leptos::wasm_bindgen::JsValue::NULL,
                "",
                Some(&self.href(id)),
            );
        }
    }
    fn select(self, id: Id) {
        if self.active.get_untracked() == id || self.ui.busy.get_untracked() {
            return;
        }
        if let Some(writer) = self.writer.get_untracked() {
            if writer.pending.try_get_untracked() == Some(true) {
                if writer.failed.get_untracked() {
                    self.ui.confirm("Tinggalkan perubahan?","Nilai belum tersimpan. Periksa nilai atau buang perubahan sebelum berpindah siswa.","Buang perubahan",true,move ||self.change(id));
                } else {
                    self.requested.set(Some(id));
                }
                return;
            }
        }
        self.change(id);
    }
}

pub fn grading(ui: Ui, w: &Workspace, c: &Class, t: &Task, requested: Option<Id>) -> AnyView {
    let list = c
        .students()
        .filter(|p| t.assigned(p.id))
        .collect::<Vec<_>>();
    let count = list.len();
    let selected = list
        .iter()
        .find(|p| Some(p.id) == requested)
        .or_else(|| {
            list.iter().find(|p| {
                let work = t.work(p.id);
                work.handed_in() && !work.returned && work.grade.score.is_some()
            })
        })
        .or_else(|| {
            list.iter().find(|p| {
                let work = t.work(p.id);
                work.handed_in() && !work.returned
            })
        })
        .or_else(|| list.first())
        .map_or(0, |p| p.id);
    let selection = Selection {
        ui,
        class: c.id,
        task: t.id,
        active: RwSignal::new(selected),
        requested: RwSignal::new(None),
        writer: RwSignal::new(None),
    };
    let stats = t.stats();
    let missing = count.saturating_sub(stats.submitted());
    let metrics = [
        (
            "Diserahkan",
            stats.on_time,
            format!("tepat waktu dari {count} siswa"),
            "info",
        ),
        ("Belum", missing, "perlu diingatkan".to_string(), "error"),
        (
            "Terlambat",
            stats.late,
            if t.due != 0 {
                format!("setelah {}", w.label_date(t.due))
            } else {
                "setelah tenggat".into()
            },
            "warn",
        ),
        (
            "Dinilai",
            stats.graded,
            format!("dari {} diserahkan", stats.submitted()),
            "success",
        ),
    ];
    let picker = if count > 0 {
        roster(selection, t, &list)
    } else {
        ().into_any()
    };
    let panel = move || {
        let student = selection.active.get();
        let data = ui.data.get_untracked();
        let Some(c) = data.class(selection.class) else {
            return ().into_any();
        };
        let Some(t) = c.task(selection.task) else {
            return ().into_any();
        };
        if student == 0 {
            return empty(
                "Belum ada siswa",
                "Bagikan kode kelas atau undang siswa dari tab Orang.",
            )
            .into_any();
        }
        let name = data.person(student).name;
        let actions = if t.work(student).handed_in() {
            "Panel nilai"
        } else {
            "Penyerahan"
        };
        let panels = work_panels(selection, &data, c, t, student);
        view! {
            <div class="panel-triggers">
                {panel_button("grade-roster","user",name)}
                {panel_button("grade-panel","file",actions.to_string())}
            </div>
            {panels}
        }
        .into_any()
    };
    let (discussion, class_messages) = comment_box(ui, w, c, Thread::Task(t.id), &t.comments);
    view!{
        <div class="grading">
            <header class="tool-head">
                <div>
                    <div class="breadcrumb"><a href=c.href("tugas")>"Tugas"</a>" › "{t.title.clone()}</div>
                    <h1>"Pekerjaan siswa"</h1>
                </div>
                <div class="actions">{chip(w.deadline(t.due),"info")}{export_dialog(c.id,Some(t.id))}</div>
            </header>
            <div class="metrics">
                {metrics.into_iter().map(|(name,n,desc,tone)|metric(name,n.to_string(),&desc,tone)).collect_view()}
            </div>
            <div class="mark-grid" class:no-students=count==0>{picker}{panel}</div>
            <details class="grading-discussion">
                <summary>{icon("comment",19)}{move ||format!("Komentar kelas ({})",class_messages.with(Vec::len))}{icon("down",18)}</summary>
                {discussion}
            </details>
        </div>
    }.into_any()
}

pub fn metric(name: &str, number: String, detail: &str, tone: &str) -> AnyView {
    view!{
        <div class=format!("metric {tone}")>
            <span>{name.to_string()}</span><strong>{number}</strong><small>{detail.to_string()}</small>
        </div>
    }.into_any()
}

fn roster(selection: Selection, t: &Task, list: &[&Person]) -> AnyView {
    let query = RwSignal::new(String::new());
    let filter = RwSignal::new(0usize);
    let stats = t.stats();
    let counts = [
        ("Semua", list.len()),
        ("Diserahkan", stats.on_time),
        ("Belum", list.len().saturating_sub(stats.submitted())),
        ("Terlambat", stats.late),
    ];
    let entries = StoredValue::new(
        list.iter()
            .map(|p| {
                let w = t.work(p.id);
                let group = if !w.handed_in() {
                    2
                } else if w.late {
                    3
                } else {
                    1
                };
                (p.id, p.name.to_lowercase(), group)
            })
            .collect::<Vec<_>>(),
    );
    let shown = Memo::new(move |_| {
        let group = filter.get();
        let search = query.get().trim().to_lowercase();
        entries.with_value(|list| {
            list.iter()
                .filter(|(_, name, g)| (group == 0 || group == *g) && name.contains(&search))
                .map(|(id, _, _)| *id)
                .collect::<Vec<_>>()
        })
    });
    let keys = move |ev: ev::KeyboardEvent| {
        let ids = shown.get_untracked();
        if ids.is_empty() {
            return;
        }
        let i = ids
            .iter()
            .position(|id| *id == selection.active.get_untracked());
        let target = match ev.key().as_str() {
            "ArrowDown" => i.map_or(0, |n| (n + 1).min(ids.len() - 1)),
            "ArrowUp" => i.map_or(ids.len() - 1, |n| n.saturating_sub(1)),
            _ => return,
        };
        ev.prevent_default();
        let id = ids[target];
        selection.select(id);
        use leptos::wasm_bindgen::JsCast;
        if let Some(el) = document().get_element_by_id(&format!("pupil-{id}")) {
            let _ = el.unchecked_into::<web_sys::HtmlElement>().focus();
        }
    };
    let rows=list.iter().map(|p|{
        let id=p.id;
        let work=t.work(id);
        let (s,tone)=work.status();
        let score=work.returned_score().map_or_else(||"—".to_owned(),|v|format!("{v}/{}",t.points));
        view!{
            <div class="pupil-entry" hidden=move ||!shown.with(|ids|ids.contains(&id))>
                {profile_photo(p,36)}
                <span class="grow"><strong>{profile_name(p)}</strong>{chip(s,tone)}</span>
                <button class="pupil" type="button" id=format!("pupil-{id}") title=format!("Buka pekerjaan {}",p.name)
                    aria-pressed=move ||(selection.active.get()==id).to_string() on:click=move |_|selection.select(id)>
                    <span class="sr">{format!("Buka pekerjaan {} · {s} ",p.name)}</span>{score}{icon("right",17)}
                </button>
            </div>
        }
    }).collect_view();
    view!{
        <div id="grade-roster" class="mark-roster compact-sheet" role="complementary" aria-label="Daftar siswa">
            {panel_heading("Pilih siswa")}
            <label class="student-search">{icon("search",19)}
                <input type="search" placeholder="Cari siswa" aria-label="Cari siswa" on:input=move |ev|query.set(event_target_value(&ev))/>
            </label>
            <div class="actions">
                {counts.into_iter().enumerate().map(|(i,(name,n))|view!{
                    <button class="btn" class:tonal=move ||filter.get()==i class:outline=move ||filter.get()!=i
                        aria-pressed=move ||(filter.get()==i).to_string() on:click=move |_|filter.set(i)>{format!("{name} {n}")}</button>
                }).collect_view()}
            </div>
            <div class="pupils" on:keydown=keys>
                {rows}
                <p class="muted" hidden=move ||!shown.with(Vec::is_empty)>"Tidak ada siswa yang cocok."</p>
            </div>
        </div>
    }.into_any()
}

fn work_panels(selection: Selection, w: &Workspace, c: &Class, t: &Task, student: Id) -> AnyView {
    let Selection {
        ui, class, task, ..
    } = selection;
    let person = w.person(student);
    let work = t.work(student);
    let version = work.versions.len();
    let mut initial = work.grade.clone();
    initial.levels.resize(t.rubric.len(), None);
    let notes = RwSignal::new(initial.notes.clone());
    let grade = RwSignal::new(initial);
    let feedback_input = NodeRef::<leptos::html::Textarea>::new();
    // A published grade is immutable here. Patch only the annotation or feedback
    // the server accepted, keeping the selected pupil, file, page and zoom.
    let delete_saved = move |comment: Option<Id>| {
        if ui.busy.get_untracked() {
            return;
        }
        let action = match comment {
            Some(comment) => Edit::DeleteNote {
                target: NoteTarget::Grade {
                    task,
                    student,
                    version,
                },
                comment,
            },
            None => Edit::DeleteFeedback {
                task,
                student,
                version,
            },
        };
        ui.busy.set(true);
        spawn_local(async move {
            let result = api::edit(class, action).await;
            ui.busy.try_set(false);
            if ui.data.is_disposed() {
                return;
            }
            match result {
                Ok(reply) => {
                    let patch = |g: &mut Grade| {
                        if let Some(id) = comment {
                            g.notes.retain(|n| n.comment.id != id);
                        } else {
                            g.feedback.clear();
                            g.feedback_author = 0;
                        }
                    };
                    ui.data.update_untracked(|data| {
                        let space = std::sync::Arc::make_mut(data);
                        if let Some(work) = space
                            .classes
                            .iter_mut()
                            .find(|c| c.id == class)
                            .and_then(|c| c.tasks.iter_mut().find(|t| t.id == task))
                            .and_then(|t| t.works.get_mut(&student))
                            .filter(|w| w.versions.len() == version)
                        {
                            patch(&mut work.grade);
                            space.revision.clear();
                        }
                    });
                    if !grade.is_disposed() {
                        grade.update(patch);
                        if let Some(id) = comment {
                            notes.update(|list| list.retain(|n| n.comment.id != id));
                        } else if let Some(el) = feedback_input.get_untracked() {
                            el.set_value("");
                        }
                    }
                    ui.toast(reply.message);
                }
                Err(error) => ui.error(error),
            }
        });
    };
    let (private, private_messages) =
        comment_box(ui, w, c, Thread::Private { task, student }, &work.messages);
    let messages = view! {
        <details class="private-thread" open=!work.messages.is_empty()>
            <summary>{icon("comment",18)}{move ||format!("Percakapan pribadi ({})",private_messages.with(Vec::len))}{icon("down",16)}</summary>
            {private}
        </details>
    };
    if !work.handed_in() {
        selection.writer.set(None);
        let text = if work.revision {
            "Menunggu revisi"
        } else {
            "Siswa belum menyerahkan"
        };
        let remove = (!c.archived)
            .then(|| Callback::new(move |note: Note| delete_saved(Some(note.comment.id))));
        let revision_notes = work.revision.then(|| {
            view! {
                <div class="revision-notes">
                    {move ||{
                        let workspace=ui.data.get_untracked();
                        notes.with(|list|list.iter().map(|note|view!{
                            <blockquote>{note.quote.clone()}</blockquote>
                            {note_box(ui,note,&workspace,remove)}
                        }).collect_view())
                    }}
                </div>
            }
        });
        let reminder=(!c.archived).then(||view!{
            <button class="btn primary" on:click=move |_|ui.edit(class,Edit::Remind{task,student})>{icon("bell",18)}"Kirim pengingat"</button>
        });
        return view!{
            <div class="no-submission">
                <div class="empty">{circle("task",c.color())}<h2>{text}</h2><p>{profile_name(&person)}</p>{reminder}</div>
            </div>
            <div id="grade-panel" class="mark-panel compact-sheet" role="complementary" aria-label="Status penyerahan">
                {panel_heading("Penyerahan")}
                <h2>{if work.revision{"Revisi diminta"}else{"Belum diserahkan"}}</h2>
                {revision_notes}
                {messages}
            </div>
        }.into_any();
    }
    let returned = work.returned;
    let editable = !c.archived && !returned;

    let initial_status = if returned {
        "Dikembalikan"
    } else if work.grade.score.is_some() {
        "Tersimpan otomatis"
    } else {
        ""
    };
    let writer = Autosave::new(
        ui,
        class,
        GradeMode::Draft,
        initial_status.to_string(),
        move |mode| {
            let mut grade = grade.get_untracked();
            grade.notes = notes.get_untracked();
            Edit::Grade {
                task,
                student,
                version,
                grade,
                mode,
            }
        },
        move |_| {
            ui.data.update_untracked(|data| {
                if let Some(saved) = std::sync::Arc::make_mut(data)
                    .classes
                    .iter_mut()
                    .find(|c| c.id == class)
                    .and_then(|c| c.tasks.iter_mut().find(|t| t.id == task))
                    .and_then(|t| t.works.get_mut(&student))
                {
                    saved.grade = grade.get_untracked();
                    saved.grade.notes = notes.get_untracked();
                }
            });
        },
    );
    selection.writer.set(Some(writer));
    Effect::new(move |_| {
        if let Some(target) = selection.requested.get() {
            if writer.failed.get() {
                selection.requested.set(None);
            } else if !writer.pending.get() {
                selection.change(target);
            }
        }
    });
    let previous = RwSignal::new(version);
    let set_note = SaveNote::new(move |(note, accepted)| {
        notes.update(|v| v.push(note));
        writer.change();
        accepted.run(());
    });
    let remove = (!c.archived).then(|| {
        Callback::new(move |note: Note| {
            if editable {
                notes.update(|v| {
                    if let Some(i) = v.iter().position(|n| n == &note) {
                        v.remove(i);
                    }
                });
                writer.change();
            } else {
                delete_saved(Some(note.comment.id));
            }
        })
    });
    let preview = documents(
        ui,
        work,
        previous,
        notes,
        editable.then_some(set_note),
        remove,
    );
    let owns_feedback = work.grade.feedback.is_empty()
        || work.grade.feedback_author == w.me.id
        || (work.grade.feedback_author == 0 && t.author == w.me.id);

    let clear_feedback=(!c.archived && owns_feedback).then(||view!{
        <button class="ib red delete-comment" type="button" title="Hapus komentar pribadi" aria-label="Hapus komentar pribadi"
            hidden=move ||grade.with(|g|g.feedback.is_empty()) disabled=move ||previous.get()!=version||ui.busy.get()
            on:click=move |_|ui.confirm("Hapus komentar pribadi?", "Nilai dan rubrik siswa akan tetap tersimpan.","Hapus",true,move ||{
                if editable{
                    grade.update(|g|g.feedback.clear());
                    if let Some(el)=feedback_input.get_untracked(){el.set_value("");}
                    writer.change();
                }else{
                    delete_saved(None);
                }
            })>{icon("trash",18)}</button>
    });
    let total = t.points;
    let rubric=t.rubric.iter().enumerate().map(|(i,criterion)|{
        let levels=criterion.levels();
        let opts=["Sangat baik","Baik","Cukup"].into_iter().zip(levels).enumerate().map(|(index,(name,value))|{
            let selected=move ||grade.with(|g|g.levels[i]==Some(value)) && !levels[..index].contains(&value);
            view!{
                <button type="button" disabled=move ||!editable || previous.get()!=version || levels[..index].contains(&value)
                    aria-label=format!("{} · {} {} poin",criterion.name,name,value) aria-pressed=move ||selected().to_string()
                    on:click=move |_|{
                        grade.update(|g|{g.levels[i]=Some(value);g.score=Some(g.levels.iter().flatten().sum());});
                        writer.change();
                    }>
                    <span>{name}</span>" "<strong>{value}</strong>
                </button>
            }
        }).collect_view();
        view!{
            <div class="criterion">
                <div class="spread"><strong>{criterion.name.clone()}</strong><span class="muted">{format!("{} poin",criterion.max)}</span></div>
                <div class="levels">{opts}</div>
            </div>
        }
    }).collect_view();
    let direct = t.rubric.is_empty() && editable;
    let score = if direct {
        view!{
            <input type="number" name="score" aria-label="Nilai" min=0 max=total placeholder="—"
                disabled=move ||previous.get()!=version
                value=work.grade.score.map(|n|n.to_string()).unwrap_or_default()
                on:input=move |e|{grade.update(|g|g.score=event_target_value(&e).parse().ok());writer.change();}/>
        }.into_any()
    } else {
        view!{<strong>{move ||grade.with(|g|g.score.map(|s|s.to_string()).unwrap_or_else(||"—".into()))}</strong>}.into_any()
    };
    let submit = move |mode| writer.finish(mode, Some(selection.href(student)));
    let ask = move |_| {
        ui.confirm("Minta revisi?","Siswa dapat menyerahkan versi baru. Komentar pribadi akan dikirim beserta permintaan revisi.","Minta revisi",false,move ||submit(GradeMode::Revise))
    };
    let controls=(!c.archived).then(||view!{
        <div class="return-actions">
            {editable.then(||view!{
                <button class="btn primary" disabled=move ||ui.busy.get() || previous.get()!=version
                    on:click=move |_|submit(GradeMode::Return)>"Kembalikan"</button>
            })}
            <button class="btn outline" disabled=move ||ui.busy.get() || previous.get()!=version on:click=ask>"Minta revisi"</button>
        </div>
    });
    let similarity=work.similarity.map(|n|view!{
        <small class="overlap">{format!("Kemiripan tertinggi {n}% dengan penyerahan lain. Periksa konteks sebelum menilai.")}</small>
    });
    view!{
        {preview}
        <div id="grade-panel" class="mark-panel compact-sheet" role="complementary" aria-label="Panel nilai" data-pending=move ||writer.pending.get().to_string() data-autosave=move ||writer.state()>
            {panel_heading("Panel nilai")}
            <h2 class="mark-name">{profile_name(&person)}</h2>
            <div class="spread mark-score">
                <div>{score}<span>{format!(" / {total}")}</span></div>
                <button class="chip" class:success=move ||!writer.failed.get() class:error=move ||writer.failed.get()
                    aria-live="polite" hidden=move ||writer.status.get().is_empty()
                    on:click=move |_|{if writer.failed.get_untracked(){writer.change();}}>{move ||writer.status.get()}</button>
            </div>
            <p class="muted" hidden=move ||previous.get()==version>"Pilih versi terbaru untuk memberi nilai."</p>
            {rubric}
            {similarity}
            <div class="field feedback-field" data-paper=format!("feedback-{task}-{student}")>
                <span><label for="grade-feedback">"Komentar pribadi"</label></span>
                {clear_feedback}
                <textarea id="grade-feedback" node_ref=feedback_input name="feedback" maxlength="3000" rows="3" readonly=move ||!editable || !owns_feedback || previous.get()!=version
                    on:input=move |e|{grade.update(|g|g.feedback=event_target_value(&e));writer.change();}>{work.grade.feedback.clone()}</textarea>
            </div>
            {controls}
            {messages}
        </div>
    }.into_any()
}

fn documents(
    ui: Ui,
    work: &Work,
    version: RwSignal<usize>,
    notes: RwSignal<Vec<Note>>,
    annotate: Option<SaveNote>,
    remove: Option<Callback<Note>>,
) -> AnyView {
    let count = work.versions.len();
    let versions = StoredValue::new(work.versions.clone());
    let selected = RwSignal::new(0usize);
    let viewer = move || {
        let v = version.get();
        let i = selected.get();
        let file = versions.with_value(|items| {
            items
                .get(v.saturating_sub(1))
                .and_then(|row| row.files.get(i))
                .cloned()
        });
        let Some(file) = file else {
            return empty("Tidak ada lampiran", "Berkas tidak ditemukan.").into_any();
        };
        let status = if count > 1 {
            view!{
                <select class="chip neutral" aria-label="Versi penyerahan" on:change=move |e|{
                    selected.set(0);
                    version.set(event_target_value(&e).parse().unwrap_or(count));
                }>
                    {(1..=count).rev().map(|n|view!{<option value=n selected=n==v>{format!("Versi {n}")}</option>}).collect_view()}
                </select>
            }.into_any()
        } else {
            chip("Versi 1", "neutral")
        };
        let reader = reader(
            ui,
            &file,
            Reader {
                status,
                download: true,
                readers: false,
                popup: false,
                notes,
                annotate: if v == count { annotate } else { None },
                remove: if v == count { remove } else { None },
            },
        );
        let files = versions.with_value(|items| items[v - 1].files.clone());
        view!{
            {(files.len()>1).then(||view!{
                <div class="file-picker">
                    {files.iter().enumerate().map(|(n,f)|view!{
                        <button aria-pressed=(i==n).to_string() on:click=move |_|selected.set(n)>{f.name.clone()}</button>
                    }).collect_view()}
                </div>
            })}
            {reader}
        }.into_any()
    };
    view! {<div class="work-reader">{viewer}</div>}.into_any()
}
