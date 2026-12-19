use super::*;
use crate::{api, model::*};
use leptos::{ev, prelude::*, task::spawn_local, wasm_bindgen::JsCast};

pub fn choose_file(id: &str) {
    if let Some(input) = document()
        .get_element_by_id(id)
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        input.click();
    }
}

pub fn upload_input(
    id: &'static str,
    class: Id,
    multiple: bool,
    callback: impl Fn(Vec<Attachment>) + 'static,
) -> impl IntoView {
    upload_control(id, class, None, multiple, callback)
}

pub fn answer_input(
    class: Id,
    task: Id,
    callback: impl Fn(Vec<Attachment>) + 'static,
) -> impl IntoView {
    upload_control("submission-input", class, Some(task), true, callback)
}

fn upload_control(
    id: &'static str,
    class: Id,
    answer: Option<Id>,
    multiple: bool,
    callback: impl Fn(Vec<Attachment>) + 'static,
) -> impl IntoView {
    let accept = if class == 0 {
        ".png,.jpg,.jpeg,.webp"
    } else {
        FILE_TYPES
    };
    view! {
        <span hidden>
            <input type="file" id=id accept=answer.is_none().then_some(accept) multiple=multiple data-upload=class
                data-answer=answer data-max-bytes=answer.map(|_|MAX_ANSWER_BYTES) aria-label="Pilih berkas"/>
            <input type="hidden" class="upload-output" on:change=move |ev|{
                if let Ok(files)=serde_json::from_str(&event_target_value(&ev)){callback(files);}
            }/>
        </span>
    }
}

#[derive(Clone, Copy)]
pub struct AttachmentPreview(pub RwSignal<Option<Attachment>>);

pub fn attachment_preview(ui: Ui, preview: AttachmentPreview) -> impl IntoView {
    view! {
        <dialog id="attachment-preview" aria-label="Pratinjau lampiran" on:close=move |_|{preview.0.try_set(None);}>
            {move ||{
                let Some(file) = preview.0.get() else {return ().into_any()};
                let data = ui.data.get_untracked();
                let mut download = true;
                let mut notes = vec![];
                for class in &data.classes {
                    if !data.me.teacher() {
                        for work in class.tasks.iter().filter_map(|task|task.works.get(&data.me.id)) {
                            if work.returned || work.revision {
                                notes.extend(work.grade.notes.iter().filter(|n|n.file==file.key).cloned());
                            }
                        }
                    }
                    for material in class.materials.iter().filter(|m|m.file().key==file.key) {
                        notes.extend(material.notes.iter().cloned());
                        if !data.me.teacher() {
                            download &= material.download;
                            if !class.archived {
                                let (class,id) = (class.id,material.id);
                                spawn_local(async move {let _=api::edit(class,Edit::Open{id}).await;});
                            }
                        }
                    }
                }
                reader(ui,&file,Reader{
                    status:().into_any(), download, notes:RwSignal::new(notes),
                    annotate:None,remove:None,readers:false,popup:true,
                })
            }}
        </dialog>
    }
}

pub fn attachment(file: &Attachment) -> AnyView {
    let content = view! {
        <span class="file-tile">{file_icon(&file.ext(),23)}</span>
        <span class="grow"><strong class="cut">{file.name.clone()}</strong><small class="cut">{file.label()}</small></span>
    };
    if file.url.is_empty() {
        let preview = expect_context::<AttachmentPreview>();
        let item = file.clone();
        return view! {
            <button type="button" class="attachment" aria-haspopup="dialog" title=file.name.clone()
                on:click=move |_|{
                    preview.0.set(Some(item.clone()));
                    request_animation_frame(move ||open("attachment-preview"));
                }>{content}</button>
        }
        .into_any();
    }
    view!{
        <a class="attachment" href=file.href() target="_blank" rel="external noopener noreferrer" title=file.name.clone()>{content}</a>
    }.into_any()
}

pub fn attachment_list(files: &[Attachment]) -> AnyView {
    if files.is_empty() {
        return ().into_any();
    }
    view! {<div class="attachments">{files.iter().map(attachment).collect_view()}</div>}.into_any()
}
pub fn editable_files(
    files: RwSignal<Vec<Attachment>>,
    on_remove: impl Fn(usize) + Copy + 'static + Send + Sync,
) -> AnyView {
    view! {<div class="attachments">
        {move ||files.get().iter().enumerate().map(|(index,f)|view!{
            <div class="file-entry">
                {attachment(f)}
                {icon_button("close",&format!("Hapus {}",f.name),move ||on_remove(index))}
            </div>
        }).collect_view()}
    </div>}
    .into_any()
}

pub fn link_dialog(
    id: &'static str,
    callback: impl Fn(Attachment) + Send + Sync + 'static,
) -> AnyView {
    let submit = move |e: ev::SubmitEvent| {
        let data = Fields::submit(&e);
        let raw = data.text("url");
        let Ok(url) = url::Url::parse(raw.trim()) else {
            show_error("Tautan tidak valid.");
            return;
        };
        if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
            show_error("Gunakan tautan http atau https.");
            return;
        }
        let name = if data.text("name").trim().is_empty() {
            url.host_str().unwrap_or_default().to_string()
        } else {
            data.text("name")
        };
        close();
        if let Ok(form) = e.target().unwrap().dyn_into::<web_sys::HtmlFormElement>() {
            form.reset();
        }
        callback(Attachment {
            url: url.to_string(),
            name,
            ..Default::default()
        });
    };
    view!{
        <Modal id=id title="Tambahkan tautan">
            <form on:submit=submit>
                <div class="stack">
                    <Field name="url" kind="url" label="Tautan *" placeholder="https://" required=true max=2048/>
                    <Field name="name" label="Judul tautan" placeholder="Nama situs jika dikosongkan"/>
                </div>
                {actions("Tambahkan",false)}
            </form>
        </Modal>
    }.into_any()
}

pub fn comment_box(
    ui: Ui,
    w: &Workspace,
    c: &Class,
    thread: Thread,
    comments: &[Comment],
) -> (AnyView, RwSignal<Vec<Comment>>) {
    let class = c.id;
    let private = matches!(thread, Thread::Private { .. });
    let allowed = (!c.archived && private) || c.can_comment(&w.me);
    let items = RwSignal::new(comments.to_vec());
    ui.observe_conversation(class, thread, items);
    let input = NodeRef::<leptos::html::Input>::new();
    let read_only = c.archived;
    let edit = move |action: Edit| {
        if ui.busy.get_untracked() {
            return;
        }
        ui.busy.set(true);
        spawn_local(async move {
            let sent = matches!(action, Edit::Comment { .. });
            let result = api::edit(class, action).await;
            ui.busy.try_set(false);
            if ui.data.is_disposed() {
                return;
            }
            match result {
                Ok(response) => {
                    if let Some(messages) = response.comments {
                        ui.set_conversation(class, thread, items, messages);
                        if sent {
                            if let Some(el) = input.get_untracked() {
                                el.set_value("");
                            }
                        }
                    }
                    ui.toast(response.message);
                }
                Err(e) => ui.error(e),
            }
        });
    };
    let send = move |e: ev::SubmitEvent| {
        let body = Fields::submit(&e).text("body");
        if !body.trim().is_empty() {
            edit(Edit::Comment { thread, body });
        }
    };
    let (label, remove) = if private {
        ("Tambahkan komentar pribadi", "Hapus komentar pribadi")
    } else {
        ("Tambahkan komentar kelas", "Hapus komentar kelas")
    };
    let rows = move || {
        let w = ui.data.get_untracked();
        items.with(|list|list.iter().map(|comment|{
            let person=w.person(comment.author);
            let id=comment.id;
            let can_remove=!read_only && (comment.author==w.me.id || (!private && w.me.teacher()));
            view!{
                <div class="comment-item" data-paper=format!("comment-{id}")>
                    {profile_photo(&person,32)}
                    <div class="grow"><strong>{profile_name(&person)}</strong><small>{format!(" · {} {}",w.label_date(comment.at),w.label_time(comment.at))}</small><p>{comment.body.clone()}</p></div>
                    {can_remove.then(||view!{
                        <button type="button" class="ib red delete-comment" title=remove aria-label=remove
                            disabled=move ||ui.busy.get()
                            on:click=move |_|ui.confirm(format!("{remove}?"),"Komentar akan hilang dari percakapan untuk semua peserta. Tindakan ini tidak dapat dibatalkan.","Hapus",true,
                                move ||edit(Edit::DeleteComment{thread,comment:id}))>{icon("trash",18)}</button>
                    })}
                </div>
            }
        }).collect_view())
    };
    let view=view!{
        <div class="comments">
            {rows}
            {allowed.then(||view!{
                <form class="comment-form" on:submit=send>
                    {avatar(&w.me,32)}
                    <label class="grow">
                        <input node_ref=input required maxlength="3000" type="text" name="body" placeholder=label aria-label=label autocomplete="off" readonly=move ||ui.busy.get()/>
                        <button type="submit" class="ib blue" aria-label="Kirim komentar" disabled=move ||ui.busy.get()>{icon("send",18)}</button>
                    </label>
                </form>
            })}
        </div>
    }.into_any();
    (view, items)
}

pub fn export_dialog(c: Id, task: Option<Id>) -> AnyView {
    let extra = task.map(|id| format!("&task={id}")).unwrap_or_default();
    view!{
        <button class="btn outline" on:click=move |_|open("export")>{icon("download",18)}"Ekspor nilai"</button>
        <Modal id="export" title="Ekspor nilai">
            <p>"Pilih format berkas untuk nilai yang sudah dikembalikan."</p>
            <div class="actions end">
                <button class="btn text" on:click=move |_|close()>"Batal"</button>
                <a class="btn outline" rel="external" href=format!("/ekspor/{c}?format=csv{extra}") download="nilai.csv" on:click=move |_|close()>"CSV"</a>
                <a class="btn primary" rel="external" href=format!("/ekspor/{c}?format=xlsx{extra}") download="nilai.xlsx" on:click=move |_|close()>"XLSX"</a>
            </div>
        </Modal>
    }.into_any()
}

pub fn account_action(ui: Ui, input: Account) {
    if ui.busy.get_untracked() {
        return;
    }
    ui.busy.set(true);
    spawn_local(async move {
        let result = api::account(input).await;
        ui.finish(result, None, None).await;
    });
}
