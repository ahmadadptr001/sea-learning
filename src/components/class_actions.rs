use crate::{components::*, model::*};
use leptos::{ev, prelude::*};

pub fn confirm_archive(ui: Ui, id: Id, title: &str, from_home: bool) {
    ui.confirm(
        "Arsipkan kelas?",
        format!("“{title}” akan dipindahkan ke Arsip bagi semua anggota. Materi, pekerjaan, dan nilai tetap dapat dibaca. Anda bisa memulihkan kelas kapan saja."),
        "Arsipkan",false,
        move ||ui.apply(id,Edit::Archive(true),(!from_home).then(||"/dashboard/arsip".into()),Some(Undo::Archive(id))),
    );
}

fn leave(ui: Ui, id: Id, owner: bool, title: &str) {
    if owner {
        ui.leaving.set(id);
        open("owner-leave");
        return;
    }
    ui.confirm(
        "Keluar dari kelas?",
        format!("Anda akan keluar dari “{title}”. Kelas, agenda, dan berkasnya tidak lagi bisa diakses. Pekerjaan dan nilai tetap tersimpan jika Anda bergabung kembali."),
        "Keluar dari kelas",true,
        move ||ui.apply(id,Edit::Leave{successor:None},Some("/dashboard".into()),None),
    );
}

pub fn class_menu(ui: Ui, w: &Workspace, c: &Class, from_home: bool) -> AnyView {
    let id = c.id;
    let owner = w.me.id == c.owner;
    let title = c.title(false);
    let label = title.clone();
    let archive_title = title.clone();
    let manage = w.me.teacher() && !c.archived;
    view!{
        <details class="menu class-menu">
            <summary class="ib" title="Opsi kelas" aria-label=format!("Opsi kelas {title}")>{icon("more",22)}</summary>
            <div class="popup">
                <a href=c.href("orang")>{icon("user",19)}{if manage{"Kelola anggota"}else{"Anggota kelas"}}</a>
                {(!c.archived).then(||view!{
                    <a href=format!("/dashboard/kalender/{id}")>{icon("calendar",19)}"Kalender kelas"</a>
                })}
                {(owner && !c.archived).then(||view!{
                    <a href=c.href("setelan")>{icon("settings",19)}"Setelan kelas"</a>
                    <button type="button" on:click=move |_|confirm_archive(ui,id,&archive_title,from_home)>{icon("archive",19)}"Arsipkan kelas"</button>
                })}
                {(owner && c.archived).then(||view!{
                    <button type="button" on:click=move |_|ui.apply(id,Edit::Archive(false),None,Some(Undo::Restore(id)))>
                        {icon("refresh",19)}"Pulihkan kelas"
                    </button>
                })}
                {(!owner || !c.archived).then(||view!{
                    <button type="button" class="red" on:click=move |_|leave(ui,id,owner,&label)>{icon("logout",19)}"Keluar dari kelas"</button>
                })}
            </div>
        </details>
    }.into_any()
}

pub fn leave_button(ui: Ui, w: &Workspace, c: &Class) -> AnyView {
    let id = c.id;
    let title = c.title(false);
    if w.me.id == c.owner {
        return ().into_any();
    }
    view!{
        <button type="button" class="btn text red leave-button" on:click=move |_|leave(ui,id,false,&title)>
            {icon("logout",19)}"Keluar dari kelas"
        </button>
    }.into_any()
}

pub fn owner_leave_dialog(ui: Ui) -> impl IntoView {
    let submit = move |ev: ev::SubmitEvent| {
        let data = Fields::submit(&ev);
        let id = ui.leaving.get_untracked();
        let successor = data.id("successor");
        if id != 0 && successor != 0 {
            ui.apply(
                id,
                Edit::Leave {
                    successor: Some(successor),
                },
                Some("/dashboard".into()),
                None,
            );
        }
    };
    view! {
        <Modal id="owner-leave" title="Keluar sebagai pemilik kelas">
            {move ||ui.data.with(|w|{
                let class=ui.leaving.get();
                let Some(c)=w.class(class).filter(|c|c.owner==w.me.id && !c.archived) else{return ().into_any()};
                let teachers=c.teachers().filter(|p|p.id!=w.me.id).collect::<Vec<_>>();
                if teachers.is_empty(){
                    return view!{
                        <p>"Kelas perlu memiliki satu pemilik. Undang guru pendamping lewat tab Orang. Setelah guru itu bergabung, Anda dapat mengalihkan kepemilikan dan keluar."</p>
                        <p>"Jika kelas sudah selesai, Anda juga bisa mengarsipkannya."</p>
                        <div class="actions end">
                            <button type="button" class="btn text" on:click=move |_|close()>"Batal"</button>
                            <a class="btn primary" href=c.href("orang") on:click=move |_|close()>"Buka tab Orang"</a>
                        </div>
                    }.into_any();
                }
                view!{
                    <form on:submit=submit>
                        <p>{format!("Pilih pemilik baru untuk “{}”. Guru yang dipilih akan mengelola kelas dan Anda akan kehilangan akses.",c.title(false))}</p>
                        <label class="field">
                            <span>"Pemilik baru"</span>
                            <select name="successor" required>
                                <option value="" selected disabled>"Pilih guru pendamping"</option>
                                {teachers.into_iter().map(|teacher|view!{
                                    <option value=teacher.id>{teacher.name.clone()}</option>
                                }).collect_view()}
                            </select>
                        </label>
                        {actions("Alihkan dan keluar",true)}
                    </form>
                }.into_any()
            })}
        </Modal>
    }
}
