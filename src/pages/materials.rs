use crate::{api, components::*, model::*};
use leptos::{ev, prelude::*, task::spawn_local};

pub fn studio(ui: Ui, w: &Workspace, c: &Class, path: &[&str]) -> AnyView {
    let teacher = w.me.teacher();
    let can_edit = teacher && !c.archived;
    let class = c.id;
    let requested = path.first().and_then(|s| s.parse::<Id>().ok());
    let selected_topic = if path.first() == Some(&"topik") {
        path.get(1).and_then(|x| x.parse().ok())
    } else {
        None
    };
    let selected = if let Some(id) = selected_topic {
        c.materials.iter().find(|m| m.topic == id)
    } else {
        requested
            .and_then(|id| c.material(id))
            .or_else(|| c.materials.first())
    };
    let topic = selected_topic
        .or_else(|| selected.map(|m| m.topic))
        .or_else(|| c.topics.first().map(|t| t.id))
        .unwrap_or(0);
    let destination = RwSignal::new(topic);
    let edit_topic = RwSignal::new(Topic::default());
    let start_topic = move || {
        edit_topic.set(Topic::default());
        open("edit-topic");
    };
    let create = move |files: Vec<Attachment>| {
        let topic = destination.get_untracked();
        ui.busy.set(true);
        spawn_local(async move {
            let mut last = 0;
            let mut errors = Vec::new();
            for f in files {
                let title = if f.url.is_empty() {
                    f.name
                        .rsplit_once('.')
                        .map(|(n, _)| n.to_string())
                        .unwrap_or_else(|| f.name.clone())
                } else {
                    f.name.clone()
                };
                let action = Edit::Material {
                    id: 0,
                    topic,
                    title,
                    file: Some(f),
                    state: Visibility::Draft,
                    at: 0,
                    download: true,
                };
                match api::edit(class, action).await {
                    Ok(r) => last = r.id,
                    Err(msg) => errors.push(msg),
                }
            }
            ui.busy.try_set(false);
            if last > 0 && ui.refresh().await {
                ui.go(&format!("/dashboard/kelas/{class}/materi/{last}"));
                ui.toast("Materi disimpan sebagai draf");
            }
            if let Some(msg) = errors.first() {
                ui.error(msg.clone());
            }
        });
    };
    let controls=can_edit.then(||view!{
        <div class="actions">
            <button class="btn outline" on:click=move |_|start_topic()>"Buat topik"</button>
            <button class="btn primary" on:click=move |_|choose_file("lesson-input") disabled=move ||ui.busy.get()>{icon("upload",18)}"Unggah materi"</button>
        </div>
        {upload_input("lesson-input",class,true,create)}
        {link_dialog("lesson-link",move |file|create(vec![file]))}
        <Modal id="edit-topic" title="Topik">
            <form on:submit=move |ev:ev::SubmitEvent|{
                let f=Fields::submit(&ev);
                let id=edit_topic.with_untracked(|t|t.id);
                let name=f.text("name");
                spawn_local(async move{
                    let result=api::edit(class,Edit::Topic{id,name}).await;
                    let target=if id==0 {result.as_ref().ok().map(|r|format!("/dashboard/kelas/{class}/materi/topik/{}",r.id))}else{None};
                    ui.finish(result,target,None).await;
                });
            }>
                <label class="field"><span>"Nama topik *"</span><input required name="name" maxlength="100" prop:value=move ||edit_topic.get().name/></label>
                <div class="actions end"><button type="button" class="btn text" on:click=move |_|close()>"Batal"</button>
                    <button class="btn primary">{move ||if edit_topic.get().id==0{"Buat"}else{"Simpan"}}</button></div>
            </form>
        </Modal>
    });
    let tree = structure(
        ui,
        c,
        selected.map(|m| m.id),
        destination,
        can_edit,
        edit_topic,
    );
    let content = if let Some(m) = selected {
        let id = m.id;
        if !teacher && !c.archived {
            Effect::new(move |_| {
                spawn_local(async move {
                    let _ = api::edit(class, Edit::Open { id }).await;
                });
            });
        }
        let notes = RwSignal::new(m.notes.clone());
        let display = reader(
            ui,
            m.file(),
            Reader {
                download: teacher || m.download,
                status: chip(m.state.label(), m.state.tone()),
                notes,
                readers: teacher,
                popup: false,
                annotate: can_edit.then(|| {
                    SaveNote::new(move |(note, accepted)| {
                        material_note(
                            ui,
                            class,
                            id,
                            notes,
                            Edit::MaterialNote { id, note },
                            Some(accepted),
                        );
                    })
                }),
                remove: can_edit.then(|| {
                    Callback::new(move |note: Note| {
                        material_note(
                            ui,
                            class,
                            id,
                            notes,
                            Edit::DeleteNote {
                                target: NoteTarget::Material(id),
                                comment: note.comment.id,
                            },
                            None,
                        );
                    })
                }),
            },
        );
        let detail = teacher.then(|| detail(ui, w, c, m, can_edit));
        view! {{display}{detail}}.into_any()
    } else {
        let explanation = if can_edit {
            "Seret berkas ke sini atau pilih Unggah materi. Maksimal 100 MB per berkas."
        } else {
            "Materi yang diterbitkan guru akan tampil di sini."
        };
        view!{
            <div class="drop-area">
                <div class="empty"><span>{icon("upload",32)}</span><h2>"Belum ada materi"</h2><p>{explanation}</p>
                    {can_edit.then(||view!{<button class="btn outline" on:click=move |_|choose_file("lesson-input")>"Pilih berkas"</button>})}
                </div>
            </div>
        }.into_any()
    };
    let title = selected
        .map(|m| m.title.clone())
        .unwrap_or_else(|| c.topic(topic).to_owned());
    view!{
        <div class="studio" data-dropzone=can_edit.then_some("lesson-input")>
            <header class="tool-head">
                <div class="grow">
                    <div class="breadcrumb"><a href=c.href("materi")>"Materi"</a>" › "{c.topic(topic).to_string()}</div>
                    <h1>{title}</h1>
                </div>
                {controls}
            </header>
            <div class="panel-triggers">
                {panel_button("material-tree","folder","Daftar materi".to_string())}
                {(teacher&&selected.is_some()).then(||panel_button("lesson-details","settings","Detail materi".to_string()))}
            </div>
            <div class="studio-grid" class:two = !teacher>
                <div id="material-tree" role="complementary" class="tree compact-sheet" aria-label="Struktur materi">
                    {panel_heading("Daftar materi")}
                    <div class="spread">
                        <h2>"Materi"</h2>
                        {can_edit.then(||view!{
                            <div class="row">
                                {icon_button("link","Tambahkan tautan",move ||open("lesson-link"))}
                                {icon_button("plus","Tambah topik",start_topic)}
                            </div>
                        })}
                    </div>
                    {tree}
                    {teacher.then(||view!{<div class="legend"><span class="green">"●"<span>"Terbit"</span></span><span class="amber">"●"<span>"Draf"</span></span><span class="blue">"●"<span>"Terjadwal"</span></span></div>})}
                </div>
                {content}
            </div>
        </div>
    }.into_any()
}

fn material_note(
    ui: Ui,
    class: Id,
    id: Id,
    notes: RwSignal<Vec<Note>>,
    action: Edit,
    accepted: Option<Callback<()>>,
) {
    if ui.busy.get_untracked() {
        return;
    }
    let deleted = match &action {
        Edit::DeleteNote { comment, .. } => Some(*comment),
        _ => None,
    };
    ui.busy.set(true);
    spawn_local(async move {
        let result = api::edit(class, action).await;
        ui.busy.try_set(false);
        if ui.data.is_disposed() {
            return;
        }
        match result {
            Ok(response) => {
                // Keep the current document, page, zoom and scroll position.
                let update = |list: &mut Vec<Note>| {
                    if let Some(comment) = deleted {
                        list.retain(|n| n.comment.id != comment);
                    } else if let Some(saved) = response.note.as_deref() {
                        list.push(saved.clone());
                    }
                };
                ui.data.update_untracked(|data| {
                    if let Some(material) = std::sync::Arc::make_mut(data)
                        .classes
                        .iter_mut()
                        .find(|c| c.id == class)
                        .and_then(|c| c.materials.iter_mut().find(|m| m.id == id))
                    {
                        update(&mut material.notes);
                    }
                });
                if !notes.is_disposed() {
                    notes.update(update);
                    if let Some(done) = accepted {
                        done.run(());
                    }
                    ui.toast(if deleted.is_some() {
                        "Komentar pada dokumen dihapus"
                    } else {
                        "Komentar ditambahkan"
                    });
                }
            }
            Err(e) => ui.error(e),
        }
    });
}

fn structure(
    ui: Ui,
    c: &Class,
    current: Option<Id>,
    target: RwSignal<Id>,
    editable: bool,
    edit_topic: RwSignal<Topic>,
) -> AnyView {
    let mut topics = c.topics.clone();
    if topics.is_empty() || c.materials.iter().any(|m| m.topic == 0) {
        topics.push(Topic {
            id: 0,
            name: "Tanpa topik".into(),
        });
    }
    let class = c.id;
    let dragging = RwSignal::new(None::<(bool, Id)>);
    let drop_at = move |ev: ev::DragEvent, topic: Id, before: Id| {
        if let Some((group, id)) = dragging.get_untracked() {
            ev.prevent_default();
            ev.stop_propagation();
            dragging.set(None);
            let action = if group {
                Edit::MoveTopic { id, before: topic }
            } else {
                Edit::MoveMaterial { id, topic, before }
            };
            ui.edit(class, action);
        }
    };
    topics.into_iter().filter_map(|t|{
        let topic=t.id;
        let items=c.materials.iter().filter(|m|m.topic==topic).collect::<Vec<_>>();
        if !editable && items.is_empty(){return None;}
        let count=items.len();
        let selected=target.get_untracked()==topic;
        let expanded=RwSignal::new(true);
        let files=items.iter().enumerate().map(|(index,m)|{
            let id=m.id;
            let status=m.state.label();
            let tone=match m.state{Visibility::Published=>"green",Visibility::Scheduled=>"blue",Visibility::Draft=>"amber"};
            let prev=if index==0{None}else{Some(items[index-1].id)};
            let after=items.get(index+2).map(|v|v.id).unwrap_or(0);
            view!{
                <div class="tree-file" class:chosen=(current==Some(id))
                    on:dragover=move |e|e.prevent_default() on:drop=move |e|drop_at(e,topic,id)>
                    {editable.then(||view!{
                        <button class="handle" type="button" draggable="true" title="Seret atau gunakan tombol panah untuk mengurutkan" aria-label=format!("Pindahkan {}",m.title)
                            on:dragstart=move |ev|{
                                dragging.set(Some((false,id)));
                                if let Some(d)=ev.data_transfer(){let _=d.set_data("text/plain",&id.to_string());}
                            }
                            on:dragend=move |_|dragging.set(None)
                            on:keydown=move |ev|{
                                let before=match ev.key().as_str(){"ArrowUp"=>prev,"ArrowDown" if index+1<count=>Some(after),_=>None};
                                if let Some(before)=before{ev.prevent_default();ui.edit(class,Edit::MoveMaterial{id,topic,before});}
                            }>{icon("grip",16)}</button>
                    })}
                    <a href=c.href(&format!("materi/{id}")) aria-current=(current==Some(id)).then_some("page") title=format!("{} · {status}",m.title)>
                        {file_icon(&m.file().ext(),18)}<span class="cut grow">{m.title.clone()}</span>
                        <span class=tone aria-label=status role="img" title=status>"●"</span>
                    </a>
                </div>
            }
        }).collect_view();
        let menu=(editable && topic!=0).then(||{
            let original=t.clone();
            view!{
                <details class="menu">
                    <summary class="ib" aria-label=format!("Opsi topik {}",t.name)>{icon("more",17)}</summary>
                    <div class="popup">
                        <button on:click=move |_|{target.set(topic);choose_file("lesson-input");}>{icon("upload",18)}"Unggah ke topik"</button>
                        <button on:click=move |_|{edit_topic.set(original.clone());open("edit-topic");}>{icon("edit",18)}"Ubah nama"</button>
                        <button class="red" on:click=move |_|ui.confirm("Hapus topik?","Materi dan tugas dipindahkan ke Tanpa topik.","Hapus",true,move ||ui.edit(class,Edit::DeleteTopic{id:topic}))>{icon("trash",18)}"Hapus topik"</button>
                    </div>
                </details>
            }
        });
        Some(view!{
            <div class="topic-tree" on:dragover=move |e|e.prevent_default() on:drop=move |e|drop_at(e,topic,0)>
                <div class="topic-heading">
                    <button type="button" draggable=if editable && topic!=0 {"true"}else{"false"}
                        on:dragstart=move |ev|{
                            dragging.set(Some((true,topic)));
                            if let Some(d)=ev.data_transfer(){let _=d.set_data("text/plain",&topic.to_string());}
                        }
                        on:dragend=move |_|dragging.set(None)
                        aria-expanded=move ||expanded.get().to_string()
                        class:active=move || target.get()==topic && (!selected || current.is_none())
                        on:click=move |_|{
                            if target.get_untracked()==topic || !expanded.get_untracked(){expanded.update(|v|*v = !*v);}
                            target.set(topic);
                        }>
                        {icon("down",16)}<span class="cut grow">{t.name.clone()}</span><small>{count}</small>
                    </button>
                    {menu}
                </div>
                <div hidden=move ||!expanded.get()>
                    {files}
                    {(count==0&&editable).then(||view!{
                        <button class="new-file" on:click=move |_|{target.set(topic);choose_file("lesson-input");}>{icon("plus",17)}"Tambah berkas"</button>
                    })}
                </div>
            </div>
        })
    }).collect_view().into_any()
}

fn detail(ui: Ui, w: &Workspace, c: &Class, m: &Material, editable: bool) -> AnyView {
    let id = m.id;
    let class = c.id;
    let zone = w.prefs.zone;
    let name = RwSignal::new(m.title.clone());
    let topic = RwSignal::new(m.topic);
    let state = RwSignal::new(m.state);
    let download = RwSignal::new(m.download);
    let dirty = RwSignal::new(false);
    let activity = RwSignal::new(false);
    let when = RwSignal::new(m.publish_at);
    let save = move |file: Option<Attachment>| {
        if name.get_untracked().trim().is_empty() {
            ui.error("Nama materi wajib diisi.");
            return;
        }
        ui.edit(
            class,
            Edit::Material {
                id,
                topic: topic.get_untracked(),
                title: name.get_untracked(),
                file,
                state: state.get_untracked(),
                at: when.get_untracked(),
                download: download.get_untracked(),
            },
        );
    };
    let open_count = m.opens.len();
    let total = c.students().count();
    let uploaded = m.file().uploaded;
    let versions=m.files.iter().enumerate().rev().map(|(index,f)|view!{
        <div class="version-row">
            <div class="grow"><strong class="cut">{format!("v{} · {}",index+1,f.name)}</strong>
                <small>{format!("{} · {}",w.label_date(f.uploaded),f.label())}</small></div>
            {if f.url.is_empty(){super::super::components::download(f).into_any()}else{icon_link("link","Buka",f.href()).into_any()}}
        </div>
    }).collect_view();
    let readers = || {
        c.students().map(|p|view!{
        <div class="version-row">{profile_photo(p,32)}<div class="grow"><strong>{profile_name(p)}</strong>
            <small>{m.opens.get(&p.id).map(|at|format!("Dibuka {} · {}",w.label_date(*at),w.label_time(*at))).unwrap_or_else(||"Belum dibuka".into())}</small></div>
        </div>
    }).collect_view()
    };
    let all_readers = readers();
    let activity_list = readers();
    let sub = match m.state {
        Visibility::Draft => "Draf · hanya guru".into(),
        Visibility::Scheduled => format!(
            "Terjadwal {} · {}",
            w.label_date(m.publish_at),
            w.label_time(m.publish_at)
        ),
        Visibility::Published => format!("Terbit sejak {}", w.label_date(m.publish_at)),
    };
    view!{
        <div id="lesson-details" role="complementary" class="lesson-detail compact-sheet" data-pending=move ||dirty.get().to_string() aria-label="Detail dan aktivitas materi">
            {panel_heading("Detail materi")}
            <div class="segment">
                <button aria-pressed=move ||(!activity.get()).to_string() on:click=move |_|activity.set(false)>"Detail"</button>
                <button aria-pressed=move ||activity.get().to_string() on:click=move |_|activity.set(true)>"Aktivitas"</button>
            </div>
            <div class="details-content" hidden=move ||activity.get()>
                <fieldset class="stack" disabled = !editable>
                    <label class="field"><span>"Nama"</span>
                        <input maxlength="180" required prop:value=move ||name.get() value=m.title.clone()
                            on:input=move |e|{name.set(event_target_value(&e));dirty.set(true);}/>
                    </label>
                    <label class="field"><span>"Topik"</span>
                        <select name="topic" on:change=move |e|{
                            topic.set(event_target_value(&e).parse().unwrap_or_default());save(None);
                        }>
                            {c.topics.iter().map(|t|view!{<option value=t.id selected=t.id==m.topic>{t.name.clone()}</option>}).collect_view()}
                            <option value="0" selected=m.topic==0>"Tanpa topik"</option>
                        </select>
                    </label>
                    <button class="btn outline" hidden=move ||!dirty.get() on:click=move |_|save(None)>"Simpan nama"</button>
                    <div class="publish-card">
                        <label class="option-row">
                            <span><strong>"Terbitkan ke kelas"</strong><small>{sub}</small></span>
                            <input type="checkbox" role="switch" aria-label="Terbitkan ke kelas" class="switch"
                                checked=m.live() prop:checked=move ||state.get()==Visibility::Published
                                on:change=move |e|{state.set(if event_target_checked(&e){Visibility::Published}else{Visibility::Draft});save(None);}/>
                        </label>
                        {(!m.live()&&editable).then(||view!{
                            <div class="actions">
                                <button type="button" class="link" on:click=move |_|open("lesson-schedule")>{if m.state==Visibility::Scheduled {"Ubah jadwal"}else{"Jadwalkan"}}</button>
                                {(m.state==Visibility::Scheduled).then(||view!{<button class="link red" on:click=move |_|{state.set(Visibility::Draft);save(None);}>"Batalkan jadwal"</button>})}
                            </div>
                        })}
                        <label class="option-row">
                            <span><strong>"Izinkan unduhan"</strong><small>"Siswa dapat menyimpan berkas"</small></span>
                            <input type="checkbox" role="switch" class="switch" aria-label="Izinkan unduhan" checked=m.download
                                on:change=move |e|{download.set(event_target_checked(&e));save(None);}/>
                        </label>
                    </div>
                </fieldset>
                <div class="detail-card">
                    <button class="read-progress" on:click=move |_|open("readers")>
                        <span class="spread"><strong>"Sudah dibuka"</strong><span>{format!("{open_count} dari {total} siswa")}</span></span>
                        <progress max=total.max(1) value=open_count aria-label="Sudah dibuka"></progress>
                    </button>
                    <dl class="lesson-info">
                        <div><dt>"Ukuran"</dt><dd>{if m.file().url.is_empty(){m.file().size()}else{"Tautan".into()}}</dd></div>
                        <div><dt>"Diunggah"</dt><dd>{profile_name(&w.person(m.author))}{format!(" · {}",w.label_date(uploaded))}</dd></div>
                        <div><dt>"Versi"</dt><dd><button on:click=move |_|open("history")>{format!("v{} · Riwayat",m.files.len())}</button></dd></div>
                    </dl>
                </div>
                {editable.then(||view!{
                    <div class="detail-danger" data-paper=format!("material-{id}")>
                        <button class="btn text red" on:click=move |_|ui.confirm("Hapus materi?","Materi akan dihapus dari kelas. Anda dapat mengurungkannya dalam 10 detik.","Hapus",true,move ||{
                            ui.apply(class,Edit::DeleteMaterial{id,undo:false},Some(format!("/dashboard/kelas/{class}/materi")),Some(Undo::Material(class,id)));
                        })>"Hapus materi"</button>
                    </div>
                })}
            </div>
            <div hidden=move ||!activity.get()>
                <h2>{format!("Pembaca · {open_count} dari {total}")}</h2>{activity_list}
            </div>
            <Modal id="readers" title=format!("Sudah dibuka · {open_count} dari {total} siswa")>
                {all_readers}<div class="actions end"><button class="btn text" on:click=move |_|close()>"Tutup"</button></div>
            </Modal>
            <Modal id="history" title="Riwayat versi">
                {versions}
                <div class="actions end">
                    <button class="btn text" on:click=move |_|close()>"Tutup"</button>
                    {editable.then(||view!{<button class="btn primary" on:click=move |_|choose_file("new-version")>"Unggah versi baru"</button>})}
                </div>
            </Modal>
            {upload_input("new-version",class,false,move |files|{if let Some(f)=files.into_iter().next(){close();save(Some(f));}})}
            <Modal id="lesson-schedule" title="Jadwalkan penerbitan">
                <form on:submit=move |ev:ev::SubmitEvent|{
                    let f=Fields::submit(&ev);
                    let at=timestamp(&f.text("at"),zone);
                    if at<=chrono::Utc::now().timestamp(){ui.error("Pilih tanggal dan jam yang akan datang.");return;}
                    when.set(at);state.set(Visibility::Scheduled);save(None);
                }>
                    <Field label="Tanggal dan jam" name="at" kind="datetime-local" required=true value=input_date(when.get_untracked(),zone)/>
                    {actions("Jadwalkan",false)}
                </form>
            </Modal>
        </div>
    }.into_any()
}
