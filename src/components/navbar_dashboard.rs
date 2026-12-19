use crate::{api, components::*, model::*, pages::login::demo};
use leptos::{prelude::*, task::spawn_local};

fn href_has(href: &str, part: &str) -> bool {
    href.contains(part)
}

pub fn topbar(ui: Ui, w: &Workspace, c: Option<&Class>) -> AnyView {
    let teacher = w.me.teacher();
    let unread = move || {
        ui.notices
            .with(|list| list.iter().filter(|n| !n.read).count())
    };
    let flip = if teacher { Role::Siswa } else { Role::Guru };
    let alerts = move || {
        let w = ui.data.get_untracked();
        ui.notices.with(|list|list.iter().map(|n|{
            let id=n.id;
            // Judul notifikasi berbentuk "Kategori · rincian"; pisahkan agar
            // baris mudah dipindai tanpa mengubah isi pesan.
            let (head, detail) = match n.title.split_once(" · ") {
                Some((head, detail)) => (head.to_string(), detail.to_string()),
                None => (n.title.clone(), String::new()),
            };
            let (symbol, tone) = if n.title.contains("dikembalikan") || n.title.contains("dinilai") {
                ("check", "success")
            } else if n.title.starts_with("Tenggat") || n.title.contains("Pengingat dari") {
                ("calendar", "warn")
            } else if n.title.starts_with("Ringkasan") || href_has(&n.href, "/kalender") {
                ("calendar", "neutral")
            } else if n.title.contains("pengumuman") || n.title.contains("mengomentari") {
                ("comment", "info")
            } else if n.title.contains("bergabung") || href_has(&n.href, "/orang") {
                ("user", "info")
            } else if href_has(&n.href, "/materi/") {
                ("folder", "success")
            } else if href_has(&n.href, "/tugas/") {
                ("task", "info")
            } else {
                ("bell", "neutral")
            };
            view! {
                <a class:unread = !n.read href=n.href.clone() on:click=move |_|ui.mark_read(id)>
                    <span class=format!("notice-icon {tone}") aria-hidden="true">{icon(symbol,18)}</span>
                    <span class="notice-text">
                        <strong>{head}</strong>
                        {(!detail.is_empty()).then(||view!{<small>{detail}</small>})}
                        <small class="notice-time">{format!("{} · {}",w.label_date(n.time),w.label_time(n.time))}</small>
                    </span>
                    {(!n.read).then(||view!{
                        <span class="notice-dot" aria-hidden="true"></span>
                        <span class="sr">"Belum dibaca"</span>
                    })}
                </a>
            }
        }).collect_view())
    };
    view!{
        <header class="topbar" inert=move ||ui.drawer.get()>
            <a class="skip" href="#utama">"Langsung ke isi"</a>
            <button class="ib hamburger" aria-label="Menu" aria-controls="sidebar"
                aria-expanded=move ||if ui.mobile.get(){ui.drawer.get().to_string()}else{(!ui.folded.get()).to_string()}
                on:click=move |_|ui.toggle_sidebar()>{icon("menu",22)}</button>
            {brand(true)}
            {c.map(|c|view!{
                <details class="menu picker">
                    <summary class="btn line" aria-label=format!("Pilih kelas · {}",c.title(false))><span class="cut">{c.title(false)}</span>{icon("down",18)}</summary>
                    <div class="popup">
                        {w.active().map(|other|view!{<a href=other.href("")><span class="class-avatar" style:background-color=other.color()>{other.info.name.chars().next().unwrap_or('?')}</span>{other.title(false)}</a>}).collect_view()}
                        {(!c.archived && c.owner==w.me.id).then(||view!{<a href=c.href("setelan")>{icon("settings",20)}"Setelan kelas"</a>})}
                        <button on:click=move |_|open("join-create")>{icon("plus",20)}{if teacher {"Buat kelas"}else{"Gabung kelas"}}</button>
                    </div>
                </details>
            })}
            {search(ui,w)}
            <div class="right-nav">
                <button class="ib" aria-label=if teacher {"Buat kelas"}else{"Gabung kelas"} title=if teacher {"Buat kelas"}else{"Gabung kelas"}
                    on:click=move |_|open("join-create")>{icon("plus",22)}</button>
                <details class="menu shortcuts">
                    <summary class="ib" aria-label="Aplikasi" title="Aplikasi">{icon("apps",22)}</summary>
                    <div class="popup">
                        <a href="/dashboard">{icon("home",20)}"Beranda"</a>
                        <a href="/dashboard/kalender">{icon("calendar",20)}"Kalender"</a>
                        <a href=if teacher {"/dashboard/perlu-dinilai"}else{"/dashboard/tugas"}>{icon("task",20)}{if teacher {"Perlu dinilai"}else{"Tugas saya"}}</a>
                        <a href="/bantuan">{icon("help",20)}"Pusat bantuan"</a>
                    </div>
                </details>
                <details class="menu">
                    <summary class="ib" title="Notifikasi" aria-label=move ||format!("Notifikasi · {} belum dibaca",unread())>
                        {icon("bell",24)}
                        {move ||(unread()>0).then(|| view!{<span class="badge">{unread()}</span>})}
                    </summary>
                    <div class="popup notifications">
                        <div class="spread">
                            <h2>"Notifikasi"</h2>
                            <button class="link" hidden=move ||unread()==0 on:click=move |_|ui.mark_read(0)>"Tandai dibaca"</button>
                        </div>
                        <p class="muted" hidden=move ||!ui.notices.with(Vec::is_empty)>"Belum ada notifikasi."</p>
                        {alerts}
                    </div>
                </details>
                <details class="menu">
                    <summary class="ib account" aria-label="Akun" title="Akun">{avatar(&w.me,36)}</summary>
                    <div class="popup account-panel">
                        <div class="row">{profile_photo(&w.me,40)}<div class="grow"><strong><a class="profile-name" href=w.me.profile()>{w.me.name.clone()}</a></strong><small>{w.me.login.clone()}</small></div></div>
                        <a href="/dashboard/pengaturan">{icon("settings",20)}"Setelan akun"</a>
                        <a href="/bantuan">{icon("help",20)}"Pusat bantuan"</a>
                        {w.me.demo.then(||view!{<button on:click=move |_|demo(flip)>{icon("refresh",20)}{format!("Beralih ke demo {}",if teacher {"siswa"}else{"guru"})}</button>})}
                        <button on:click=move |_|spawn_local(async move{
                            match api::account(Account::Logout).await {Ok(_)=>redirect("/"),Err(e)=>ui.error(e)}
                        })>{icon("logout",20)}"Keluar"</button>
                    </div>
                </details>
            </div>
        </header>
        {class_dialog(ui,w)}
    }.into_any()
}

fn search(ui: Ui, w: &Workspace) -> AnyView {
    let mut index = Vec::new();
    for c in w.active() {
        index.push((c.title(false), "Kelas".into(), c.href("")));
        for m in &c.materials {
            index.push((
                m.title.clone(),
                format!("Materi · {}", c.title(true)),
                c.href(&format!("materi/{}", m.id)),
            ));
        }
        for t in c.tasks.iter().filter(|t| !t.deleted) {
            index.push((
                t.title.clone(),
                format!("Tugas · {}", c.title(true)),
                w.task_href(c, t),
            ));
        }
        for p in &c.people {
            index.push((
                p.name.clone(),
                format!(
                    "{} · {}",
                    if p.teacher() { "Guru" } else { "Siswa" },
                    c.title(true)
                ),
                p.profile(),
            ));
        }
    }
    let query = RwSignal::new(String::new());
    let visible = RwSignal::new(false);
    let matches = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        if q.trim().is_empty() {
            return vec![];
        }
        index
            .iter()
            .filter(|(name, label, _)| format!("{name} {label}").to_lowercase().contains(q.trim()))
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
    });
    view!{
        <div class="top-search" class:opened=move ||visible.get()>
            <button class="ib mobile-search" aria-label="Cari" on:click=move |_|{visible.set(true);request_animation_frame(move ||{
                use leptos::wasm_bindgen::JsCast;
                if let Some(el)=document().get_element_by_id("site-search") {let _=el.unchecked_into::<web_sys::HtmlInputElement>().focus();}
            });}>{icon("search",21)}</button>
            <div class="search-wrap" on:focusout=move |e|{
                if e.related_target().is_none(){visible.set(false);}
            }>
                <label class="search">
                    {icon("search",22)}
                    <input id="site-search" type="search" autocomplete="off" placeholder="Cari materi, tugas, dan siswa" aria-label="Cari materi, tugas, dan siswa"
                        prop:value=move ||query.get() on:input=move |e|{visible.set(true);query.set(event_target_value(&e));}
                        on:focus=move |_|visible.set(true)
                        on:keydown=move |ev|{
                            if ev.key()=="Escape"{query.set(String::new());visible.set(false);}
                            if ev.key()=="Enter" {
                                if let Some((_,_,href))=matches.get_untracked().first(){query.set(String::new());visible.set(false);ui.visit(href.clone());}
                            }
                        }/>
                </label>
                <button type="button" class="ib close-search" aria-label="Tutup pencarian" on:click=move |_|{query.set(String::new());visible.set(false);}>{icon("close",20)}</button>
                <div class="search-results popup" hidden=move ||!visible.get()||query.get().trim().is_empty()>
                    {move ||if matches.get().is_empty(){view!{<p>"Tidak ada hasil pencarian."</p>}.into_any()}
                    else {matches.get().into_iter().map(|(name,label,href)|view!{
                        <a href=href on:click=move |_|{query.set(String::new());visible.set(false);}><span>{name}<small>{label}</small></span></a>
                    }).collect_view().into_any()}}
                </div>
            </div>
        </div>
    }.into_any()
}

fn class_dialog(ui: Ui, w: &Workspace) -> AnyView {
    let teacher = w.me.teacher();
    let valid = RwSignal::new(false);
    let default_theme = w.active().filter(|c| c.owner == w.me.id).count() % COLORS.len();
    let submit = move |ev: leptos::ev::SubmitEvent| {
        let f = Fields::submit(&ev);
        let cmd = if teacher {
            let mut info = Settings::default();
            read_settings(&f, &mut info);
            Command::Create(info)
        } else {
            Command::Join {
                code: join_code(&f.text("code")).unwrap_or_default(),
            }
        };
        ui.busy.set(true);
        spawn_local(async move {
            let reply = api::change(cmd).await;
            let path = reply
                .as_ref()
                .ok()
                .map(|r| format!("/dashboard/kelas/{}", r.id));
            ui.finish(reply, path, None).await;
        });
    };
    let person = avatar(&w.me, 40);
    let name = w.me.name.clone();
    let login = w.me.login.clone();
    view!{
        <Modal id="join-create" title=if teacher {"Buat kelas"}else{"Gabung kelas"}>
            <form on:submit=submit>
                {if teacher {
                    view!{
                        <div class="stack">
                            <label class="field"><span>"Nama kelas *"</span><input name="name" required maxlength="100" autofocus on:input=move |e|valid.set(!event_target_value(&e).trim().is_empty())/></label>
                            <Field name="section" label="Bagian" max=80/>
                            <Field name="subject" label="Mata pelajaran" max=80/>
                            <Field name="room" label="Ruang" max=80/>
                            {theme_picker(default_theme)}
                        </div>
                    }.into_any()
                }else{
                    view!{
                        <div class="row join-account">{person}<div><strong>{name}</strong><small>{login}</small></div></div>
                        <p>"Masukkan kode kelas atau tempel tautan dari guru."</p>
                        <label class="field"><span>"Kode kelas"</span><input name="code" autofocus required minlength="5" maxlength="2048" placeholder="Kode atau tautan kelas"
                            on:input=move |e|{valid.set(join_code(&event_target_value(&e)).is_some());}/></label>
                        <p>"Kode terdiri dari 5 hingga 8 huruf atau angka, tanpa spasi."</p>
                    }.into_any()
                }}
                <div class="actions end"><button class="btn text" type="button" on:click=move |_|close()>"Batal"</button>
                    <button type="submit" class="btn primary" disabled=move ||!valid.get()||ui.busy.get()>{if teacher {"Buat"}else{"Gabung"}}</button>
                </div>
            </form>
        </Modal>
    }.into_any()
}
