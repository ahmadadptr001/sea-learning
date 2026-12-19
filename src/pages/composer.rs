use crate::{api, components::*, model::*};
use leptos::{ev, prelude::*, task::spawn_local};

#[derive(Clone, Copy)]
struct Composer {
    ui: Ui,
    class: Id,
    task: RwSignal<Task>,
    files: RwSignal<Vec<Attachment>>,
    save: Autosave<SaveMode>,
}
impl Composer {
    fn update(self, change: impl FnOnce(&mut Task)) {
        self.task.update(change);
        self.save.change();
    }
    fn add(self, files: Vec<Attachment>) {
        self.files.update(|list| list.extend(files));
        self.save.change();
    }
    fn leave(self) {
        let path = format!("/dashboard/kelas/{}/tugas", self.class);
        let ui = self.ui;
        let leave = move || {
            let path = path.clone();
            spawn_local(async move {
                if ui.refresh().await {
                    ui.go(&path);
                }
            });
        };
        if self.save.pending.get_untracked()
            || document()
                .query_selector("input[data-upload][aria-busy=true]")
                .ok()
                .flatten()
                .is_some()
        {
            ui.confirm("Tutup tugas?","Perubahan yang belum tersimpan akan hilang. Draf terakhir tetap tersedia di daftar tugas.","Tutup",true,leave);
        } else {
            leave();
        }
    }
    fn finish(self, mode: SaveMode) {
        self.save
            .finish(mode, Some(format!("/dashboard/kelas/{}/tugas", self.class)));
    }
}

pub fn compose(ui: Ui, w: &Workspace, c: &Class, existing: Option<&Task>, copy: bool) -> AnyView {
    let class = c.id;
    let live = !copy && existing.is_some_and(Task::live);
    let locked =
        !copy && existing.is_some_and(|t| t.works.values().any(|w| !w.versions.is_empty()));
    let prior = existing.filter(|_| !copy).and_then(|t| c.edits.get(&t.id));
    let mut initial = prior.or(existing).cloned().unwrap_or_else(|| Task {
        points: 100,
        similarity: true,
        ..Default::default()
    });
    initial.works.clear();
    initial.comments.clear();
    if copy {
        initial.id = 0;
        initial.title = format!("Salinan {}", initial.title)
            .chars()
            .take(100)
            .collect();
        initial.due = 0;
        initial.state = Visibility::Draft;
        initial.publish_at = 0;
        initial.updated = 0;
    }
    if !c.topics.iter().any(|p| p.id == initial.topic) {
        initial.topic = 0;
    }
    initial
        .targets
        .retain(|id| c.students().any(|p| p.id == *id));
    let id = initial.id;
    let schedule = existing
        .filter(|t| !copy && t.state == Visibility::Scheduled)
        .map_or(0, |t| t.publish_at);
    let zone = w.prefs.zone;
    let files = RwSignal::new(std::mem::take(&mut initial.files));
    let task = RwSignal::new(initial.clone());
    let status = if initial.updated > 0 {
        format!("Tersimpan {}", w.label_time(initial.updated))
    } else {
        "Belum disimpan".to_owned()
    };
    let save = Autosave::new(
        ui,
        class,
        SaveMode::Auto,
        status,
        move |mode| {
            let mut payload = task.get_untracked();
            payload.files = files.get_untracked();
            Edit::SaveTask {
                task: Box::new(payload),
                mode,
            }
        },
        move |reply| {
            if task.with_untracked(|t| t.id == 0) {
                task.update(|t| t.id = reply.id);
                let data = leptos::wasm_bindgen::JsValue::NULL;
                if let Ok(history) = window().history() {
                    let _ = history.replace_state_with_url(
                        &data,
                        "",
                        Some(&format!("/dashboard/kelas/{class}/tugas/{}/ubah", reply.id)),
                    );
                }
            }
        },
    );
    let editor = Composer {
        ui,
        class,
        task,
        files,
        save,
    };
    if copy {
        Effect::new(move |_| save.change());
    }
    let preview = RwSignal::new(String::new());
    let preview_open = move |_| {
        let text = task.with_untracked(|t| t.instructions.clone());
        spawn_local(async move {
            match api::preview_instructions(text).await {
                Ok(clean) if !preview.is_disposed() => {
                    preview.set(clean);
                    open("task-preview");
                }
                Err(_) => ui.toast("Gagal memuat pratinjau. Periksa koneksi Anda."),
                _ => {}
            }
        });
    };
    let submit = move |_| editor.finish(SaveMode::Publish);
    let recipient_controls = recipients(editor, c);
    let editing = live || schedule != 0;
    let rubric_controls = rubric_panel(editor, locked);
    let add_files = materials(editor, c);
    let ee = rich_editor(editor, &initial.instructions);
    let options = [
        ("late", "Izinkan pengiriman terlambat", "", initial.late),
        (
            "similarity",
            "Pemeriksaan kemiripan",
            "Bandingkan dengan karya lain",
            initial.similarity,
        ),
        ("edit", "Edit setelah diserahkan", "", initial.edit),
    ];
    let name = if live { "Ubah tugas" } else { "Tugas" };
    let classes=w.active().map(|class|view!{<option value=class.id selected=class.id==c.id>{class.title(false)}</option>}).collect_view();
    let switch_class = move |e: ev::Event| {
        let new_class = event_target_value(&e).parse::<Id>().unwrap_or(class);
        let target = event_target::<web_sys::HtmlSelectElement>(&e);
        target.set_value(&class.to_string());
        if new_class == class {
            return;
        }
        let go = move || ui.go(&format!("/dashboard/kelas/{new_class}/tugas/buat"));
        if save.pending.get_untracked() || task.with_untracked(|t| t.id != 0) {
            ui.confirm("Buka tugas baru di kelas lain?","Draf yang sudah disimpan tetap di kelas asal. Lampiran dan penerima hanya berlaku untuk kelas ini.","Buka tugas baru",false,go);
        } else {
            go();
        }
    };
    view!{
        <leptos_meta::Title text=format!("{name} · Sea Learning")/>
        <div class="composer" data-pending=move ||save.pending.get().to_string() data-autosave=move ||save.state()>
            <header class="compose-bar">
                <div class="row grow">
                    {icon_button("close","Tutup tugas",move ||editor.leave())}
                    {circle("task",COLORS[0])}<h1>{name}</h1>
                    <button class="chip neutral saved" class:red=move ||save.failed.get()
                        aria-live="polite" on:click=move |_|{if save.failed.get_untracked(){save.change();}}>
                        {move ||format!("{} · {}",if editing{"Perubahan"}else{"Draf"},save.status.get())}
                    </button>
                </div>
                <div class="actions">
                    <button class="btn text" on:click=preview_open>{icon("eye",18)}"Pratinjau"</button>
                    {(!live).then(||view!{
                        <button class="btn outline" disabled=move ||ui.busy.get() on:click=move |_|editor.finish(
                            if schedule!=0{SaveMode::Schedule(schedule)}else{SaveMode::Draft}
                        )>{if schedule!=0{"Simpan jadwal"}else{"Simpan draf"}}</button>
                    })}
                    <div class="split-action">
                        <button class="btn primary" disabled=move ||ui.busy.get() on:click=submit>
                            {if live{"Simpan perubahan"}else{"Tugaskan"}}
                        </button>
                        {(!live).then(||view!{
                            <details class="menu">
                                <summary class="btn primary" aria-label="Opsi penugasan">{icon("down",20)}</summary>
                                <div class="popup">
                                    <button on:click=move |_|open("task-schedule")>{icon("calendar",18)}"Jadwalkan"</button>
                                    <button on:click=move |_|editor.finish(SaveMode::Draft)>{icon("file",18)}"Simpan sebagai draf"</button>
                                </div>
                            </details>
                        })}
                    </div>
                </div>
            </header>
            <main class="compose-grid">
                <div class="compose-main">
                    <section class="compose-card" data-dropzone="task-input">
                        {prior.is_some().then(||view!{
                            <div class="banner-info spread">
                                <span>"Perubahan terakhir belum diterbitkan."</span>
                                <button class="link" on:click=move |_|ui.confirm("Buang perubahan?","Isi tugas akan dikembalikan ke versi terakhir yang diterbitkan atau dijadwalkan.","Buang",true,
                                    move ||ui.edit(class,Edit::DiscardEdit{id}))>"Buang perubahan"</button>
                            </div>
                        })}
                        <label class="field">
                            <span>"Judul *"</span><input type="text" name="title" required maxlength="100" placeholder="Tambahkan judul" value=initial.title.clone()
                                on:input=move |e|editor.update(|t|t.title=event_target_value(&e))/>
                            <small>{move ||task.with(|t|format!("{}/100",t.title.chars().count()))}</small>
                        </label>
                        {ee}
                        <div class="compose-files">
                            <h2>"Lampiran"</h2>
                            <div class="actions">
                                <button class="btn outline" on:click=move |_|choose_file("task-input")>{icon("upload",18)}"Unggah berkas"</button>
                                <button class="btn outline" on:click=move |_|open("task-link")>{icon("link",18)}"Tautan"</button>
                                <button class="btn outline" on:click=move |_|open("task-materials")>{icon("folder",18)}"Dari materi kelas"</button>
                            </div>
                            {upload_input("task-input",class,true,move |files|editor.add(files))}
                            {editable_files(files,move |i|{files.update(|list|{list.remove(i);});save.change();})}
                        </div>
                    </section>
                </div>
                <aside class="compose-side" aria-label="Setelan tugas">
                    <section>
                        <h2>"Untuk"</h2>
                        <label class="field"><span>"Kelas"</span>
                            <select name="class" disabled=id!=0 on:change=switch_class>{classes}</select>
                        </label>
                        {recipient_controls}
                    </section>
                    <section>
                        <h2>"Penilaian"</h2>
                        <label class="field"><span>"Poin"</span>
                            <input type="number" min="1" max="100000" name="points" value=initial.points disabled=locked
                                on:input=move |e|editor.update(|t|t.points=event_target_value(&e).parse().unwrap_or(0))/>
                        </label>
                        <label class="field"><span>"Tenggat"</span>
                            <input type="datetime-local" name="due" value=input_date(initial.due,zone)
                                on:input=move |e|editor.update(|t|t.due=timestamp(&event_target_value(&e),zone))/>
                        </label>
                        <label class="field"><span>"Topik"</span>
                            <select name="topic" on:change=move |e|editor.update(|t|t.topic=event_target_value(&e).parse().unwrap_or_default())>
                                <option value="0" selected=initial.topic==0>"Tanpa topik"</option>
                                {c.topics.iter().map(|p|view!{<option value=p.id selected=initial.topic==p.id>{p.name.clone()}</option>}).collect_view()}
                            </select>
                        </label>
                        {rubric_controls}
                        {locked.then(||view!{<small>"Poin dan rubrik terkunci karena sudah ada penyerahan."</small>})}
                    </section>
                    <section class="task-options">
                        <h2>"Setelan"</h2>
                        <div on:change=move |ev|{
                            let input=event_target::<web_sys::HtmlInputElement>(&ev);
                            let on=input.checked();
                            editor.update(|t|match input.name().as_str(){"late"=>t.late=on,"similarity"=>t.similarity=on,"edit"=>t.edit=on,_=>{}});
                        }>
                            {options.into_iter().map(|(name,label,d,on)|switch(label,d,name,on)).collect_view()}
                        </div>
                    </section>
                </aside>
            </main>
            {add_files}
            {link_dialog("task-link",move |file|editor.add(vec![file]))}
            <Modal id="task-schedule" title="Jadwalkan tugas">
                <form on:submit=move |ev:ev::SubmitEvent|{
                    let f=Fields::submit(&ev);
                    editor.finish(SaveMode::Schedule(timestamp(&f.text("at"),zone)));
                }>
                    <Field label="Waktu terbit" name="at" kind="datetime-local" required=true value=input_date(schedule,zone)/>
                    {actions("Jadwalkan",false)}
                </form>
            </Modal>
            <Modal id="task-preview" title="Pratinjau siswa">
                {move ||{
                    let t=task.get();
                    let deadline=ui.data.with_untracked(|w|w.deadline(t.due));
                    view!{
                        <h2>{if t.title.is_empty(){"Tanpa judul".to_string()}else{t.title}}</h2>
                        <p>{format!("{deadline} · {} poin",t.points)}</p>
                        <div class="rich" inner_html=preview.get()></div>
                        {attachment_list(&files.get())}
                        {rubric_summary(&t.rubric)}
                    }
                }}
                <div class="actions end"><button class="btn primary" on:click=move |_|close()>"Tutup"</button></div>
            </Modal>
        </div>
    }.into_any()
}

fn rich_editor(editor: Composer, initial: &str) -> AnyView {
    view!{
        <div class="rich-editor">
            <div class="toolbar" role="group" aria-label="Format instruksi">
                <select aria-label="Gaya teks" data-format="formatBlock">
                    <option value="p">"Teks normal"</option><option value="h2">"Judul"</option>
                    <option value="h3">"Subjudul"</option><option value="blockquote">"Kutipan"</option>
                </select>
                {[("bold","bold","Tebal"),("italic","italic","Miring"),("insertUnorderedList","list","Daftar"),("createLink","link","Sisipkan tautan")]
                    .into_iter().map(|(key,image,label)|view!{
                    <button type="button" class="ib" data-format=key aria-label=label title=label>{icon(image,18)}</button>
                }).collect_view()}
                {icon_button("upload","Lampirkan berkas",move ||choose_file("task-input"))}
            </div>
            <div id="instructions" class="rich" role="textbox" aria-multiline="true" contenteditable="true" aria-label="Instruksi"
                data-placeholder="Instruksi (opsional)" inner_html=initial.to_string()
                on:input=move |_|{
                    if let Some(element)=document().get_element_by_id("instructions"){
                        editor.update(|t|t.instructions=element.inner_html());
                    }
                }></div>
            <Modal id="inline-link" title="Sisipkan tautan">
                <form data-insert-link="true">
                    <Field label="Tautan" kind="url" name="url" placeholder="https://" required=true max=2048/>
                    {actions("Sisipkan",false)}
                </form>
            </Modal>
        </div>
    }.into_any()
}

fn recipients(editor: Composer, c: &Class) -> AnyView {
    let task = editor.task;
    let count = c.students().count();
    let chosen = RwSignal::new(task.with_untracked(|t| t.targets.clone()));
    let all = RwSignal::new(chosen.with_untracked(Vec::is_empty));
    let items=c.students().map(|p|{
        let id=p.id;
        view!{
            <label class="row">
                <input type="checkbox" name="to" value=id aria-label=format!("Pilih {}",p.name) prop:checked=move ||all.get() || chosen.with(|v|v.contains(&id))
                    on:change=move |e|{
                        if all.get_untracked(){
                            let ids=editor.ui.data.with_untracked(|w|w.class(editor.class).map(|c|c.students().map(|p|p.id).collect::<Vec<_>>()).unwrap_or_default());
                            chosen.set(ids);all.set(false);
                        }
                        let add=event_target_checked(&e);
                        chosen.update(|items|{
                            items.retain(|n|*n!=id);
                            if add{items.push(id);}
                        });
                    }/>
                {profile_photo(p,30)}<span>{profile_name(p)}</span>
            </label>
        }
    }).collect_view();
    view!{
        <button class="field select-like" title="Pilih siswa" aria-haspopup="dialog" on:click=move |_|{
            let original=task.with_untracked(|t|t.targets.clone());
            all.set(original.is_empty());chosen.set(original);
            open("recipients");
        }>
            <span>"Siswa"</span>
            <span class="grow">{move ||task.with(|t|if t.targets.is_empty(){format!("Semua siswa ({count})")}else{format!("{} siswa dipilih",t.targets.len())})}</span>
            {icon("down",20)}
        </button>
        <Modal id="recipients" title="Pilih siswa">
            <form on:submit=move |e:ev::SubmitEvent|{
                e.prevent_default();
                let selected=if all.get_untracked(){vec![]}else{
                    let ids=chosen.get_untracked();
                    if ids.is_empty(){show_error("Pilih minimal satu siswa atau pilih Semua siswa.");return;}
                    ids
                };
                editor.update(|t|t.targets=selected);close();
            }>
                <div class="check-list">
                    <label class="row"><input type="checkbox" prop:checked=move ||all.get() on:change=move |ev|{all.set(event_target_checked(&ev));chosen.set(vec![]);}/><strong>{format!("Semua siswa ({count})")}</strong></label>
                    <hr/>{items}
                </div>
                {actions("Terapkan",false)}
            </form>
        </Modal>
    }.into_any()
}
fn materials(editor: Composer, c: &Class) -> AnyView {
    let files = StoredValue::new(
        c.materials
            .iter()
            .filter(|m| m.live())
            .map(|m| (m.id, m.file().clone()))
            .collect::<Vec<_>>(),
    );
    let items=c.materials.iter().filter(|m|m.live()).map(|m|{
        view!{<label class="row"><input type="checkbox" name="material" value=m.id/>{file_icon(&m.file().ext(),22)}<span>{m.title.clone()}</span></label>}
    }).collect_view();
    view!{
        <Modal id="task-materials" title="Dari materi kelas">
            <form on:submit=move |ev:ev::SubmitEvent|{
                let ids=Fields::submit(&ev).ids("material");
                let selected=files.with_value(|all|all.iter().filter(|(id,_)|ids.contains(id)).map(|(_,f)|f.clone()).collect::<Vec<_>>());
                if selected.is_empty(){show_error("Pilih materi terlebih dahulu.");return;}
                editor.add(selected);
                event_target::<web_sys::HtmlFormElement>(&ev).reset();
                close();
            }>
                <div class="check-list">{items}</div>
                {files.with_value(Vec::is_empty).then(||view!{<p>"Belum ada materi yang terbit di kelas ini."</p>})}
                {actions("Tambahkan",false)}
            </form>
        </Modal>
    }.into_any()
}

pub fn rubric_summary(criteria: &[Criterion]) -> AnyView {
    let maximum = criteria.iter().map(|r| r.max).max().unwrap_or(0).max(1);
    view!{
        <div class="rubric-bars">
            {criteria.iter().map(|r|view!{
                <div>
                    <div class="spread"><span>{r.name.clone()}</span><span>{format!("{} poin",r.max)}</span></div>
                    <progress max=maximum value=r.max aria-label=r.name.clone()></progress>
                </div>
            }).collect_view()}
        </div>
    }.into_any()
}
fn rubric_panel(editor: Composer, locked: bool) -> AnyView {
    let task = editor.task;
    let draft = RwSignal::new(Vec::<Criterion>::new());
    let sum = RwSignal::new(0u32);
    let total = move || {
        sum.set(draft.with_untracked(|d| d.iter().fold(0u32, |n, r| n.saturating_add(r.max))))
    };
    let edit = move |_| {
        let mut current = task.with_untracked(|t| t.rubric.clone());
        if current.is_empty() {
            current.push(Criterion {
                name: String::new(),
                max: task.with_untracked(|t| t.points),
            });
        }
        draft.set(current);
        total();
        open("rubric-edit");
    };
    let change = move |e: ev::SubmitEvent| {
        e.prevent_default();
        let criteria = draft.get_untracked();
        if criteria
            .iter()
            .any(|r| r.name.trim().is_empty() || r.max == 0 || r.max > 100_000)
        {
            show_error("Isi nama dan poin setiap kriteria.");
            return;
        }
        editor.update(|t| t.rubric = criteria);
        close();
    };
    view!{
        <div class="rubric-panel">
            <div class="spread">
                <strong>{move ||task.with(|t|if t.rubric.is_empty(){"Rubrik".to_owned()}else{format!("Rubrik · {} poin",t.rubric.iter().map(|r|r.max).sum::<u32>())})}</strong>
                {(!locked).then(||view!{
                    <button class="link" on:click=edit>{move ||task.with(|t|if t.rubric.is_empty(){"Tambahkan rubrik"}else{"Edit"})}</button>
                })}
            </div>
            {move ||task.with(|t|rubric_summary(&t.rubric))}
            <small class="red" hidden=move ||task.with(|t|t.rubric.is_empty() || t.rubric.iter().map(|r|r.max).sum::<u32>()==t.points)>"Total rubrik harus sama dengan poin tugas."</small>
        </div>
        <Modal id="rubric-edit" title="Rubrik penilaian">
            <form on:submit=change>
                <p>"Masukkan poin maksimal untuk tiap kriteria. Setiap kriteria memiliki tiga level nilai."</p>
                <div class="rubric-editor">
                    {move ||draft.get().into_iter().enumerate().map(|(i,r)|view!{
                        <div class="row">
                            <label class="field grow"><span>"Kriteria"</span>
                                <input name="criterion" required maxlength=80 value=r.name on:input=move |e|draft.update_untracked(|d|d[i].name=event_target_value(&e))/>
                            </label>
                            <label class="field"><span>"Poin"</span>
                                <input name="max" type="number" min=1 max=100000 required value=r.max on:input=move |e|{
                                    draft.update_untracked(|d|d[i].max=event_target_value(&e).parse().unwrap_or(0));total();
                                }/>
                            </label>
                            {icon_button("trash","Hapus kriteria",move ||{draft.update(|d|{d.remove(i);});total();})}
                        </div>
                    }).collect_view()}
                </div>
                <div class="spread">
                    <button type="button" class="btn text" disabled=move ||{draft.with(Vec::len)>=20}
                        on:click=move |_|draft.update(|d|d.push(Criterion::default()))>{icon("plus",18)}"Tambah kriteria"</button>
                    <strong>{move ||format!("{} / {} poin",sum.get(),task.with(|t|t.points))}</strong>
                </div>
                {actions("Simpan rubrik",false)}
            </form>
        </Modal>
    }.into_any()
}
