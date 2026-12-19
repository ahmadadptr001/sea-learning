use crate::{api, components::*, model::*};
use leptos::{ev, prelude::*, task::spawn_local};

fn mail(addresses: &str) -> String {
    let encoded = url::form_urlencoded::byte_serialize(addresses.as_bytes()).collect::<String>();
    format!("mailto:?bcc={encoded}")
}

fn remove(ui: Ui, class: Id, people: Vec<Id>, label: String) {
    ui.confirm("Keluarkan anggota?",format!("{label} akan kehilangan akses ke kelas dan agendanya. Pekerjaan dan nilai tetap tersimpan jika siswa bergabung kembali."),"Keluarkan",true,
        move ||ui.edit(class,Edit::Remove{people:people.clone()}));
}

pub fn people(ui: Ui, w: &Workspace, c: &Class, requested: Option<Id>) -> AnyView {
    let class = c.id;
    let teacher = w.me.teacher();
    let manage = teacher && !c.archived;
    let owner = manage && c.owner == w.me.id;
    let invite_as = RwSignal::new(Role::Siswa);
    let invitation = RwSignal::new(String::new());
    let open_invite = move |r| {
        if let Ok(Some(result)) = document().query_selector("#invite .copy-status") {
            result.set_text_content(None);
        }
        if let Ok(Some(field)) = document().query_selector("#invite input[name=login]") {
            use leptos::wasm_bindgen::JsCast;
            field
                .unchecked_into::<web_sys::HtmlInputElement>()
                .set_value("");
        }
        invite_as.set(r);
        invitation.set(String::new());
        open("invite");
    };
    let teachers=c.teachers().map(|p|{
        let id=p.id;
        let name=p.name.clone();
        view!{
            <div class="person-row">
                {profile_photo(p,40)}
                <div class="grow"><strong>{profile_name(p)}</strong><small>{if p.id==c.owner{"Pemilik kelas"}else{"Guru pendamping"}}</small></div>
                {(owner && id!=c.owner).then(||icon_button("logout","Keluarkan guru pendamping",move ||remove(ui,class,vec![id],name.clone())))}
            </div>
        }
    }).collect_view();
    let names = StoredValue::new(
        c.students()
            .map(|p| {
                (
                    p.id,
                    format!("{} {}", p.name, p.login).to_lowercase(),
                    p.login.clone(),
                )
            })
            .collect::<Vec<_>>(),
    );
    let initial = c
        .students()
        .find(|p| Some(p.id) == requested)
        .map(|p| p.name.clone())
        .unwrap_or_default();
    let query = RwSignal::new(initial.clone());
    let checked = RwSignal::new(Vec::<Id>::new());
    let count = c.students().count();
    let limit = RwSignal::new(24usize);
    let visible = Memo::new(move |_| {
        let q = query.get().trim().to_lowercase();
        names.with_value(|list| {
            list.iter()
                .filter(|(_, s, _)| s.contains(&q))
                .map(|(id, _, _)| *id)
                .collect::<Vec<_>>()
        })
    });
    let recipients = Memo::new(move |_| {
        let ids = checked.get();
        names.with_value(|list| {
            list.iter()
                .filter(|(id, _, s)| ids.contains(id) && s.contains('@'))
                .map(|(_, _, s)| s.clone())
                .collect::<Vec<_>>()
                .join(",")
        })
    });
    let students=c.students().map(|p|{
        let id=p.id;
        let name=p.name.clone();
        let login=p.login.clone();
        let show_email=login.contains('@');
        let show=move ||visible.with(|ids|ids.iter().take(limit.get()).any(|n|*n==id));
        let menu=teacher.then(||view!{
            <details class="menu">
                <summary class="ib" aria-label=format!("Opsi siswa {}",p.name)>{icon("more",20)}</summary>
                <div class="popup">
                    <a href=c.href(&format!("nilai/{id}"))>{icon("task",19)}"Lihat nilai"</a>
                    {(show_email && manage).then(||view!{<a href=mail(&login) rel="external">{icon("mail",19)}"Kirim email"</a>})}
                    {manage.then(||view!{
                        <button class="red" on:click=move |_|remove(ui,class,vec![id],name.clone())>{icon("logout",19)}"Keluarkan dari kelas"</button>
                    })}
                </div>
            </details>
        });
        view!{
            <div class="person-row" hidden=move ||!show() class:chosen=move ||checked.with(|ids|ids.contains(&id))>
                {manage.then(||view!{
                    <input type="checkbox" name="student" value=id aria-label=format!("Pilih {}",p.name)
                        prop:checked=move ||checked.with(|ids|ids.contains(&id)) on:change=move |ev|{
                            let on=event_target_checked(&ev);
                            checked.update(|v|{v.retain(|n|*n!=id);if on{v.push(id);}});
                        }/>
                })}
                {profile_photo(p,40)}
                <div class="grow"><strong>{profile_name(p)}</strong>
                    {(!login.is_empty()).then(||view!{<small>{login}</small>})}
                </div>
                {menu}
            </div>
        }
    }).collect_view();
    let bulk=manage.then(||view!{
        <div class="selection-actions actions" hidden=move ||checked.with(Vec::is_empty)>
            <strong>{move ||format!("{} dipilih",checked.with(Vec::len))}</strong>
            <a class="btn text" rel="external" hidden=move ||recipients.get().is_empty() href=move ||mail(&recipients.get())>{icon("mail",18)}"Kirim email"</a>
            <button class="btn text red" on:click=move |_|{
                let ids=checked.get_untracked();let label=format!("{} siswa",ids.len());remove(ui,class,ids,label);
            }>{icon("logout",18)}"Keluarkan dari kelas"</button>
            <button class="ib" aria-label="Batalkan pilihan" on:click=move |_|checked.set(vec![])>{icon("close",20)}</button>
        </div>
    });
    view!{
        <div class="inner people">
            <h1 class="sr">"Orang di kelas"</h1>
            <section>
                <div class="group-heading spread">
                    <h2 class="blue">"Guru"</h2>
                    {owner.then(||icon_button("plus","Undang guru",move ||open_invite(Role::Guru)))}
                </div>
                {teachers}
            </section>
            <section>
                <div class="group-heading spread">
                    <h2 class="blue">"Siswa"</h2>
                    <div class="actions">
                        <span class="muted">{format!("{count} siswa")}</span>
                        {manage.then(||icon_button("plus","Undang siswa",move ||open_invite(Role::Siswa)))}
                    </div>
                    {(count>0).then(||view!{
                        <label class="student-search">{icon("search",18)}
                            <input name="search-students" type="search" aria-label="Cari siswa" placeholder="Cari siswa" value=initial
                                on:input=move |e|{query.set(event_target_value(&e));limit.set(24);}/>
                        </label>
                    })}
                </div>
                {bulk}
                {students}
                {(count==0).then(||empty("Belum ada siswa",if manage{"Bagikan tautan kelas atau buat undangan untuk siswa."}else{"Belum ada siswa yang bergabung."}))}
                {(count>0).then(||view!{<p class="muted" hidden=move ||!visible.with(Vec::is_empty)>"Siswa tidak ditemukan."</p>})}
                <button class="btn outline" hidden=move ||{limit.get()>=visible.with(Vec::len)} on:click=move |_|limit.update(|n|*n+=24)>"Tampilkan lebih banyak"</button>
                {manage.then(||share_button(ui,c,false))}
                {leave_button(ui,w,c)}
            </section>
            {manage.then(||invite_form(ui,c,invite_as,invitation,w.mail_enabled && !w.me.demo))}
        </div>
    }.into_any()
}

fn invite_form(
    ui: Ui,
    c: &Class,
    role: RwSignal<Role>,
    invitation: RwSignal<String>,
    mail_enabled: bool,
) -> AnyView {
    let id = c.id;
    let code = c.code.clone();
    let sharing = c.info.join;
    let button = share_button(ui, c, false);
    let submit = move |ev: ev::SubmitEvent| {
        let f = Fields::submit(&ev);
        let action = Edit::Invite {
            role: role.get_untracked(),
            login: f.text("login"),
        };
        ui.busy.set(true);
        spawn_local(async move {
            let response = api::edit(id, action).await;
            ui.busy.try_set(false);
            if invitation.is_disposed() {
                return;
            }
            match response {
                Ok(data) => invitation.set(format!("{}{}", ui.origin(), data.value)),
                Err(e) => ui.error(e),
            }
        });
    };
    view!{
        <Modal id="invite" title="Undang anggota">
            <form on:submit=submit hidden=move ||!invitation.get().is_empty()>
                <p>{move ||if role.get()==Role::Guru{"Undang guru pendamping untuk membantu mengelola kelas."}else{"Undang siswa dengan akun tertentu."}}</p>
                <div class="invite-address">
                    <Field label="Email atau nomor telepon" name="login" max=254 required=true autocomplete="off"/>
                </div>
                {sharing.then(||view!{
                    <div hidden=move ||role.get()!=Role::Siswa>
                        <p>"Siswa juga bisa bergabung dengan kode "<strong>{code}</strong>" atau tautan kelas."</p>
                        {button}
                    </div>
                })}
                <div class="actions end">
                    <button type="button" class="btn text" on:click=move |_|close()>"Batal"</button>
                    <button class="btn primary" type="submit" disabled=move ||ui.busy.get()>"Buat undangan"</button>
                </div>
            </form>
            <div hidden=move ||invitation.get().is_empty()>
                <p>"Tautan khusus ini berlaku tujuh hari dan hanya dapat digunakan oleh akun yang diundang."</p>
                <label class="field invite-address">
                    <span>"Tautan undangan"</span>
                    <input id="invite-url" type="text" readonly prop:value=move ||invitation.get() on:click=move |e|{event_target::<web_sys::HtmlInputElement>(&e).select();}/>
                </label>
                <p>{if mail_enabled{"Salin tautan jika penerima belum mendapatkan email atau notifikasi."}else{"Bagikan tautan ini langsung kepada penerima. Akun yang sudah ada juga menerima notifikasi di aplikasi."}}</p>
                <p class="copy-status" role="status"></p>
                <div class="actions end">
                    <button class="btn text" on:click=move |_|close()>"Tutup"</button>
                    <button class="btn primary" data-share="copy" data-source="invite-url">{icon("copy",17)}"Salin tautan"</button>
                </div>
            </div>
        </Modal>
    }.into_any()
}
