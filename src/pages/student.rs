use crate::{components::*, model::*};
use chrono::Datelike;
use leptos::prelude::*;

fn due_group(w: &Workspace, t: &Task) -> usize {
    if t.work(w.me.id).handed_in() {
        return 4;
    }
    if t.overdue(w.now) {
        return 0;
    }
    if t.due == 0 {
        return 3;
    }
    let today = local(w.now, w.prefs.zone).date();
    let days = (local(t.due, w.prefs.zone).date() - today).num_days()
        + i64::from(today.weekday().num_days_from_monday());
    if days < 7 {
        1
    } else if days < 14 {
        2
    } else {
        3
    }
}

pub fn tasks(w: &Workspace) -> AnyView {
    let selected = RwSignal::new(0usize);
    let mut tasks: Vec<_> = w.tasks().map(|(c, t)| (due_group(w, t), c, t)).collect();
    tasks.sort_by_key(|(group, _, t)| {
        (
            *group,
            if *group == 4 {
                -t.work(w.me.id).submitted
            } else if t.due == 0 {
                i64::MAX
            } else {
                t.due
            },
        )
    });
    let late = tasks.iter().filter(|(g, _, _)| *g == 0).count();
    let done = tasks.iter().filter(|(g, _, _)| *g == 4).count();
    let assigned = tasks.len() - late - done;
    let groups=["Terlambat","Minggu ini","Minggu depan","Nanti","Selesai"].into_iter().enumerate().filter_map(|(index,name)|{
        let items=tasks.iter().filter(|(g,_,_)|*g==index).collect::<Vec<_>>();
        if items.is_empty(){return None;}
        let rows=items.iter().enumerate().map(|(n,(_,c,t))|{
            let work=t.work(w.me.id);
            let (status,tone)=work.student_status(t.overdue(w.now));
            let label=if let Some(score)=work.returned_score(){format!("Dinilai {score}/{}",t.points)}
                else if index==0{w.deadline(t.due)}
                else if index==4 {format!("Diserahkan {}",w.label_date(work.submitted))}
                else if t.due==0{"Tanpa tenggat".into()}else{w.label_date(t.due)};
            view!{
                <a href=w.task_href(c,t) class="my-task" hidden=move ||index==4 && n!=0 && selected.get()!=2>
                    {circle("task",c.color())}
                    <div class="grow"><strong>{t.title.clone()}</strong><small>{c.info.name.clone()}</small></div>
                    <div class="task-state"><span>{label}</span>{chip(status,tone)}</div>
                </a>
            }
        }).collect_view();
        Some(view!{
            <section class="task-group" hidden=move ||match selected.get(){1=>index!=0,2=>index!=4,_=>false}>
                <div class="group-heading spread"><h2>{name}</h2>
                    {(index==4 && done>1).then(||view!{<button class="link" hidden=move ||selected.get()==2 on:click=move |_|selected.set(2)>"Lihat semua"</button>})}
                </div>
                {rows}
            </section>
        })
    }).collect_view();
    let filters = [
        ("Ditugaskan", assigned),
        ("Terlambat", late),
        ("Selesai", done),
    ];
    view!{
        <div class="inner student">
            <h1>"Tugas saya"</h1><p class="muted">"Semua kelas"</p>
            <div class="actions student-filters">
                {filters.into_iter().enumerate().map(|(i,(name,count))|view!{
                    <button class="btn" class:tonal=move ||selected.get()==i class:outline=move ||selected.get()!=i
                        aria-pressed=move ||(selected.get()==i).to_string() on:click=move |_|selected.set(i)>{format!("{name} {count}")}</button>
                }).collect_view()}
            </div>
            {groups}
            <div hidden=move ||match selected.get(){1=>late>0,2=>done>0,_=>assigned+late+done>0}>
                {move ||match selected.get(){
                    1=>empty("Tidak ada tugas terlambat","Semua tenggat terlewati dengan baik.").into_any(),
                    2=>empty("Belum ada tugas selesai","Pekerjaan yang Anda serahkan akan tampil di sini.").into_any(),
                    _=>empty("Belum ada tugas","Gabung kelas dengan kode dari guru untuk mulai belajar.").into_any(),
                }}
            </div>
        </div>
    }.into_any()
}

pub fn detail(ui: Ui, w: &Workspace, c: &Class, t: &Task) -> AnyView {
    let teacher = w.person(t.author);
    let work = t.work(w.me.id);
    let card = submission(ui, w, c, t, work);
    let (comments, _) = comment_box(ui, w, c, Thread::Task(t.id), &t.comments);
    let (private, _) = comment_box(
        ui,
        w,
        c,
        Thread::Private {
            task: t.id,
            student: w.me.id,
        },
        &work.messages,
    );
    let expanded = RwSignal::new(!work.messages.is_empty());
    view!{
        <article class="inner student-detail">
            <div class="assignment-heading">
                {circle("task",c.color())}
                <div class="grow">
                    <h1 class="blue">{t.title.clone()}</h1>
                    <p class="muted">
                        {profile_name(&teacher)}{format!(" · {} · {} poin · {}",w.label_date(t.publish_at),t.points,w.deadline(t.due))}
                    </p>
                </div>
            </div>
            <div class="student-grid">
                <section>
                    <h2 class="sr">"Instruksi"</h2>
                    <div class="rich" inner_html=t.instructions.clone()></div>
                    {attachment_list(&t.files)}
                    {(!t.rubric.is_empty()).then(||view!{
                        <details class="rubric-disclosure">
                            <summary>{icon("task",18)}<strong>"Rubrik penilaian"</strong>{icon("down",17)}</summary>
                            {rubric_feedback(t,work)}
                        </details>
                    })}
                    <section class="class-thread">
                        <h2>"Komentar kelas"</h2>
                        {comments}
                        {(!c.can_comment(&w.me)).then(||view!{<p class="muted">"Komentar kelas dinonaktifkan."</p>})}
                    </section>
                </section>
                <aside aria-label="Penyerahan dan komentar pribadi">
                    {card}
                    <section class="box private-card">
                        <h2>"Komentar pribadi"</h2>
                        {(!c.archived).then(||view!{
                            <button class="link" hidden=move ||expanded.get() on:click=move |_|{
                                expanded.set(true);
                                request_animation_frame(move ||{
                                    use leptos::wasm_bindgen::JsCast;
                                    if let Ok(Some(el))=document().query_selector(".private-card input"){let _=el.unchecked_into::<web_sys::HtmlInputElement>().focus();}
                                });
                            }>{format!("Tambahkan komentar untuk {}",teacher.display())}</button>
                        })}
                        <div hidden=move ||!expanded.get()>{private}</div>
                    </section>
                </aside>
            </div>
        </article>
    }.into_any()
}

fn submission(ui: Ui, w: &Workspace, c: &Class, t: &Task, work: &Work) -> AnyView {
    let class = c.id;
    let id = t.id;
    let student = w.me.id;
    let handed = work.handed_in();
    let work_revision = work.revision;
    let overdue = t.overdue(w.now);
    let (status, tone) = work.student_status(overdue);
    let open_for_work = !c.archived && !work.returned && (!overdue || t.late || work.revision);
    let can_add = open_for_work && (!handed || t.edit);
    let files = RwSignal::new(work.files.clone());
    let save = Autosave::new(
        ui,
        class,
        SubmitMode::Draft,
        String::new(),
        move |mode| Edit::Submit {
            id,
            files: files.get_untracked(),
            mode,
        },
        move |_| {
            let current = files.get_untracked();
            ui.data.update_untracked(|data| {
                if let Some(task) = std::sync::Arc::make_mut(data)
                    .classes
                    .iter_mut()
                    .find(|c| c.id == class)
                    .and_then(|c| c.tasks.iter_mut().find(|t| t.id == id))
                {
                    task.works.entry(student).or_default().files = current;
                }
            });
        },
    );
    let change = move || {
        if !handed {
            save.change();
        } else {
            save.pending.set(true);
            save.status
                .set("Serahkan ulang untuk menyimpan perubahan.".into());
        }
    };
    let add = move |list: Vec<Attachment>| {
        if files.with_untracked(Vec::len) + list.len() > 20 {
            ui.error("Maksimal 20 lampiran. Pilih lebih sedikit berkas.");
            return;
        }
        files.update(|v| v.extend(list));
        change();
    };
    let send = move |_| {
        let n = files.with_untracked(Vec::len);
        let warning = if overdue {
            " Penyerahan ini akan ditandai terlambat."
        } else {
            ""
        };
        ui.confirm(
            if handed {
                "Serahkan versi baru?"
            } else {
                "Serahkan tugas?"
            },
            format!("Guru akan menerima {n} lampiran.{warning}"),
            "Serahkan",
            false,
            move || save.finish(SubmitMode::Submit, None),
        );
    };
    let undo = move |_| {
        ui.confirm(
            "Batalkan penyerahan?",
            "Penyerahan akan kembali menjadi draf. Serahkan kembali setelah selesai mengedit.",
            "Batalkan penyerahan",
            true,
            move || save.finish(SubmitMode::Withdraw, None),
        )
    };
    let grade = work.returned_score().map(|n| {
        view! {
            <div class="returned-score">
                <strong>{n}</strong><span>{format!(" / {}",t.points)}</span>
                {rubric_feedback(t,work)}
            </div>
        }
    });
    let feedback=(work.returned || work.revision).then(||view!{
        <div class="teacher-feedback">
            {(!work.grade.feedback.trim().is_empty()).then(||view!{<p>{work.grade.feedback.clone()}</p>})}
            {work.grade.notes.iter().map(|note|view!{
                <blockquote>{format!("“{}”",note.quote)}</blockquote>
                <p>{note.comment.body.clone()}</p>
            }).collect_view()}
        </div>
    });
    let prior=(work.versions.len()>1 || (work.revision && !work.versions.is_empty())).then(||view!{
        <details class="versions">
            <summary>{icon("refresh",16)}"Riwayat penyerahan"{icon("down",18)}</summary>
            {work.versions.iter().enumerate().rev().map(|(i,v)|view!{
                <small>{format!("Versi {} · {} {}",i+1,w.label_date(v.at),w.label_time(v.at))}</small>
                {attachment_list(&v.files)}
            }).collect_view()}
        </details>
    });
    let buttons=can_add.then(||view!{
        <details class="menu">
            <summary class="btn outline full">{icon("plus",19)}"Tambahkan atau buat"</summary>
            <div class="popup start full">
                <button on:click=move |_|choose_file("submission-input")>{icon("upload",18)}"Unggah berkas"</button>
                <button on:click=move |_|open("submit-link")>{icon("link",18)}"Tautan"</button>
                <button on:click=move |_|open("new-document")>{icon("file",18)}"Buat dokumen"</button>
            </div>
        </details>
        <button class="btn primary full" disabled=move ||ui.busy.get() || files.with(Vec::is_empty) || (handed && !save.pending.get())
            on:click=send>{if handed{"Serahkan ulang"}else{"Serahkan"}}</button>
        <button class="link" class:red=move ||save.failed.get() hidden=move ||save.status.get().is_empty()
            on:click=move |_|{if save.failed.get_untracked(){save.change();}}>{move ||save.status.get()}</button>
        <small class="answer-hint">"Semua jenis berkas, termasuk ZIP, Python, dan Rust. Maksimal 10 MB per berkas. Setiap unggahan dipindai sebelum disimpan."</small>
        {answer_input(class,id,add)}
        {link_dialog("submit-link",move |file|add(vec![file]))}
        <Modal id="new-document" title="Buat dokumen">
            <form data-document="submission-input">
                <div class="stack">
                    <Field label="Nama dokumen" name="title" required=true max=110/>
                    <label class="field"><span>"Isi dokumen"</span>
                        <textarea name="body" maxlength=100000 rows="9" required></textarea>
                    </label>
                    <small>"Dokumen akan dilampirkan sebagai berkas teks (.txt)."</small>
                </div>
                {actions("Buat dan lampirkan",false)}
            </form>
        </Modal>
    });
    view!{
        <section class="box submit-card" data-dropzone=can_add.then_some("submission-input") data-pending=move ||save.pending.get().to_string() data-autosave=move ||save.state()>
            <div class="spread"><h2>"Tugas Anda"</h2>
                {move ||{
                    let (s,tone)=if !handed && !overdue && !work_revision && !files.with(Vec::is_empty){("Draf","warn")}else{(status,tone)};
                    view!{<strong class=match tone{"warn"=>"amber","error"=>"red",_=>"green"}>{s}</strong>}
                }}
            </div>
            {grade}
            {feedback}
            {if can_add {editable_files(files,move |i|{files.update(|v|{v.remove(i);});change();})}else{attachment_list(&work.files)}}
            {handed.then(||view!{<small>{format!("Diserahkan {}, {}",w.label_date(work.submitted),w.label_time(work.submitted))}</small>})}
            {(overdue && !handed && !work.revision).then(||view!{<small class="red">{if t.late{"Tenggat lewat. Anda masih dapat menyerahkan."}else{"Tenggat lewat. Penyerahan sudah ditutup."}}</small>})}
            {c.archived.then(||view!{<small>"Kelas diarsipkan · Hanya baca"</small>})}
            {buttons}
            {(open_for_work && handed).then(||view!{<button class="btn outline full" on:click=undo>"Batalkan penyerahan"</button>})}
            {prior}
        </section>
    }.into_any()
}

fn rubric_feedback(t: &Task, work: &Work) -> AnyView {
    if t.rubric.is_empty() {
        return ().into_any();
    }
    view!{
        <dl class="rubric-feedback">
            {t.rubric.iter().enumerate().map(|(i,r)|{
                let score=if work.returned{work.grade.levels.get(i).copied().flatten()}else{None};
                view!{
                    <div class="spread"><dt>{r.name.clone()}</dt><dd>{score.map(|n|format!("{n}/{}",r.max)).unwrap_or_else(||format!("{} poin",r.max))}</dd></div>
                }
            }).collect_view()}
        </dl>
    }.into_any()
}

fn grade_label(t: &Task, w: &Workspace) -> String {
    let work = t.work(w.me.id);
    if let Some(n) = work.returned_score() {
        format!("{n}/{}", t.points)
    } else if work.revision {
        "Perlu revisi".into()
    } else if t.overdue(w.now) && !work.handed_in() {
        "Terlambat".into()
    } else {
        "—".into()
    }
}

pub fn grades(w: &Workspace) -> AnyView {
    let semesters = w
        .active()
        .map(|c| c.info.semester.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let semester = if semesters.len() == 1 {
        semesters.first().unwrap().to_string()
    } else {
        "Semua kelas".into()
    };
    let cards=w.active().map(|c|{
        let mut list=c.grades().collect::<Vec<_>>();
        list.sort_by_key(|t|std::cmp::Reverse(t.publish_at));
        let recent=list.iter().find(|t|t.work(w.me.id).returned);
        let pending=list.iter().filter(|t|!t.work(w.me.id).returned).min_by_key(|t|if t.due==0{i64::MAX}else{t.due});
        let mut highlights=Vec::new();
        if let Some(&t)=recent {highlights.push(t);}
        if let Some(&t)=pending {highlights.push(t);}
        for &t in &list {
            if highlights.len()>=2{break;}
            if !highlights.iter().any(|a|a.id==t.id){highlights.push(t);}
        }
        view!{
            <a class="grade-card" href=format!("/dashboard/nilai/{}",c.id)>
                <div style:background-color=c.color()>
                    <h2>{c.info.name.clone()}</h2>
                    {if c.info.show_grade{view!{<strong>{percent(c.average(w.me.id))}</strong>}.into_any()}
                    else{view!{<span>"Disembunyikan oleh guru"</span>}.into_any()}}
                </div>
                <section>
                    {highlights.is_empty().then(||view!{<p class="muted">"Belum ada tugas"</p>})}
                    {highlights.into_iter().map(|t|view!{
                        <p class="spread"><span>{t.title.clone()}</span><strong>{grade_label(t,w)}</strong></p>
                    }).collect_view()}
                </section>
            </a>
        }
    }).collect_view();
    view!{
        <div class="inner student">
            <h1>"Nilai saya"</h1><p class="muted">{semester}</p>
            <div class="grade-cards">{cards}</div>
            {w.active().next().is_none().then(||empty("Belum ada nilai","Nilai muncul setelah Anda mengikuti kelas dan guru mengembalikan tugas."))}
        </div>
    }.into_any()
}

pub fn subject_grades(w: &Workspace, c: &Class) -> AnyView {
    let label = if c.info.show_grade {
        format!("Nilai keseluruhan · {}", percent(c.average(w.me.id)))
    } else {
        "Nilai keseluruhan disembunyikan oleh guru".into()
    };
    view!{
        <div class="inner student subject-grades">
            <div class="spread"><h1>{c.title(false)}</h1><a class="btn text" href="/dashboard/nilai">"Nilai saya"</a></div>
            <p class="muted">{format!("{} · {label}",c.info.semester)}</p>
            {c.grades().map(|t|{
                let work=t.work(w.me.id);
                let (s,tone)=work.student_status(t.overdue(w.now));
                view!{
                    <a class="box" href=w.task_href(c,t)>
                        <div class="spread"><h2>{t.title.clone()}</h2><strong>{grade_label(t,w)}</strong></div>
                        <div class="actions"><small>{w.deadline(t.due)}</small>{chip(s,tone)}</div>
                        {rubric_feedback(t,work)}
                        {(!work.grade.feedback.is_empty()).then(||view!{<p>{work.grade.feedback.clone()}</p>})}
                    </a>
                }
            }).collect_view()}
            {c.grades().next().is_none().then(||empty("Belum ada tugas","Tugas kelas dan rincian nilai akan muncul di sini."))}
        </div>
    }.into_any()
}
