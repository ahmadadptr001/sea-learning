use crate::{api, components::*, model::*};
use leptos::{ev, prelude::*, task::spawn_local};

pub fn class_settings(ui: Ui, c: &Class) -> AnyView {
    let class = c.id;
    let info = &c.info;
    let dirty = RwSignal::new(false);
    let joining = RwSignal::new(info.join);
    let original = info.join;
    let current = StoredValue::new(info.clone());
    let submit = move |ev: ev::SubmitEvent| {
        let form = Fields::submit(&ev);
        let mut next = current.get_value();
        read_settings(&form, &mut next);
        next.join = form.on("join");
        next.semester = form.text("semester");
        next.show_archive = form.on("archive");
        next.show_grade = form.on("show_grade");
        next.show_deleted = form.on("deleted");
        next.equal_weight = form.text("grading") == "equal";
        next.allow = match form.text("allow").as_str() {
            "everyone" => StreamRule::Everyone,
            "comment" => StreamRule::Comment,
            _ => StreamRule::Teacher,
        };
        ui.edit(class, Edit::Settings(next));
    };
    let reset = move |_| {
        ui.confirm("Setel ulang kode kelas?",
        "Kode dan tautan kelas yang lama tidak bisa digunakan lagi. Siswa yang sudah bergabung tetap terdaftar.",
        "Setel ulang",false,move ||ui.edit(class,Edit::ResetCode))
    };
    let archive_title = c.title(false);
    let archive = move |_| confirm_archive(ui, class, &archive_title, false);
    let name = c.info.name.clone();
    let deleting = RwSignal::new(String::new());
    let remove = move |ev: ev::SubmitEvent| {
        let form = Fields::submit(&ev);
        if deleting.get_untracked() != current.with_value(|s| s.name.clone()) {
            return;
        }
        ui.apply(
            class,
            Edit::Delete {
                name: form.text("match"),
            },
            Some("/dashboard".into()),
            None,
        );
    };
    let code = c.code.clone();
    view!{
        <div class="inner">
            <div class="class-settings settings">
                <h1 class="sr">"Setelan kelas"</h1>
                <form on:input=move |_|dirty.set(true) on:change=move |_|dirty.set(true) on:submit=submit
                    on:reset=move |_|{dirty.set(false);joining.set(original);} data-pending=move ||dirty.get().to_string()>
                    <section class="box">
                        <h2>"Detail kelas"</h2>
                        <div class="settings-fields">
                            {class_fields(info)}
                            <Field name="semester" label="Semester" max=80 value=info.semester.clone()/>
                            {theme_picker(c.color)}
                        </div>
                    </section>
                    <section class="box">
                        <h2>"Umum"</h2>
                        <div class="option-row">
                            <div><strong>"Kode kelas"</strong><button class="link" type="button" aria-label=format!("Salin kode kelas {code}") on:click=move |_|ui.copy(code.clone())>{c.code.clone()}</button></div>
                            <div class="actions">
                                {share_button(ui,c,false)}
                                <button type="button" class="btn text" disabled=move ||dirty.get() on:click=reset>"Setel ulang"</button>
                            </div>
                        </div>
                        <hr/>
                        <label class="option-row">
                            <span><strong>"Izinkan siswa bergabung"</strong>
                                <small>{move ||if joining.get(){"Kode dan tautan kelas aktif"}else{"Kode dan tautan kelas nonaktif"}}</small>
                            </span>
                            <input type="checkbox" class="switch" role="switch" aria-label="Izinkan siswa bergabung" name="join" checked=info.join on:change=move |e|joining.set(event_target_checked(&e))/>
                        </label>
                        {switch("Tampilkan kelas yang diarsipkan","Tetap tampilkan kelas ini di navigasi setelah diarsipkan","archive",info.show_archive)}
                    </section>
                    <section class="box">
                        <h2>"Aliran"</h2>
                        <label class="option-row setting-select"><strong>"Siswa dapat"</strong>
                            <select name="allow">
                                <option value="everyone" selected=info.allow==StreamRule::Everyone>"Memposting dan berkomentar"</option>
                                <option value="comment" selected=info.allow==StreamRule::Comment>"Hanya berkomentar"</option>
                                <option value="teacher" selected=info.allow==StreamRule::Teacher>"Hanya guru yang memposting"</option>
                            </select>
                            {icon("down",22)}
                        </label>
                        <hr/>
                        {switch("Tampilkan tugas yang dihapus","Hanya untuk guru","deleted",info.show_deleted)}
                    </section>
                    <section class="box">
                        <h2>"Penilaian"</h2>
                        <label class="option-row setting-select"><strong>"Sistem penilaian"</strong>
                            <select name="grading">
                                <option value="total" selected=!info.equal_weight>"Total poin"</option>
                                <option value="equal" selected=info.equal_weight>"Bobot sama per tugas"</option>
                            </select>
                            {icon("down",22)}
                        </label>
                        <hr/>
                        {switch("Tampilkan nilai keseluruhan ke siswa","","show_grade",info.show_grade)}
                    </section>
                    <div class="settings-save actions" hidden=move ||!dirty.get()>
                        <span class="grow">"Ada perubahan yang belum disimpan."</span>
                        <button type="reset" class="btn text">"Batal"</button>
                        <button type="submit" class="btn primary" disabled=move ||ui.busy.get()>"Simpan"</button>
                    </div>
                </form>
                <section class="box danger-zone">
                    <h2 class="red">"Zona sensitif"</h2>
                    <div class="actions">
                        <button class="btn outline" disabled=move ||dirty.get() on:click=archive>"Arsipkan kelas"</button>
                        <button class="btn outline red" disabled=move ||dirty.get() on:click=move |_|{deleting.set(String::new());open("delete-class");}>"Hapus kelas"</button>
                    </div>
                </section>
            </div>
            <Modal id="delete-class" title="Hapus kelas secara permanen?">
                <form on:submit=remove>
                    <p>"Materi, tugas, penyerahan, dan nilai seluruh kelas akan terhapus. Tindakan ini tidak dapat dibatalkan."</p>
                    <p>"Ketik "<strong>{name}</strong>" untuk mengonfirmasi."</p>
                    <label class="field"><span>"Nama kelas"</span><input name="match" required autocomplete="off" prop:value=move ||deleting.get()
                        on:input=move |e|deleting.set(event_target_value(&e))/></label>
                    <div class="actions end">
                        <button class="btn text" type="button" on:click=move |_|close()>"Batal"</button>
                        <button class="btn danger" type="submit" disabled=move ||ui.busy.get() || deleting.get()!=current.with_value(|s|s.name.clone())>"Hapus permanen"</button>
                    </div>
                </form>
            </Modal>
        </div>
    }.into_any()
}

pub fn account_settings(ui: Ui, w: &Workspace) -> AnyView {
    let prefs = &w.prefs;
    let update = move |_| {
        let Some(data) = Fields::read("preferences") else {
            return;
        };
        let prefs = Preferences {
            zone: data.text("zone").parse().unwrap_or(8),
            updates: data.on("updates"),
            reminders: data.on("reminders"),
            private: data.on("private"),
            weekly: data.on("weekly"),
            dark: data.on("dark"),
            ..Default::default()
        };
        account_action(ui, Account::Preferences(prefs));
    };
    let ready = w.mail_enabled && !w.me.demo && w.me.login.contains('@');
    let description = if ready {
        "Pemberitahuan email dan aplikasi"
    } else {
        "Pemberitahuan di aplikasi"
    };
    view!{
        <div class="inner account-settings settings">
            <h1>"Setelan akun"</h1>
            <div class="profile-grid">
                {profile(ui,w)}
                <div class="settings-main">
                    <form id="preferences" on:change=update on:submit=move |e|e.prevent_default()>
                        <fieldset disabled=move ||ui.busy.get()>
                            <section class="box">
                                <h2>"Preferensi"</h2>
                                <div class="settings-fields">
                                    <label class="field"><span>"Bahasa"</span>
                                        <select name="language"><option value="id">"Bahasa Indonesia"</option></select>
                                    </label>
                                    <label class="field"><span>"Zona waktu"</span>
                                        <select name="zone">
                                            {[(7,"WIB (UTC+7)"),(8,"WITA (UTC+8)"),(9,"WIT (UTC+9)")].into_iter().map(|(zone,label)|view!{
                                                <option value=zone selected=zone==prefs.zone>{label}</option>
                                            }).collect_view()}
                                        </select>
                                    </label>
                                </div>
                                {switch("Mode gelap","Gunakan tema gelap di beranda publik dan ruang kelas","dark",prefs.dark)}
                            </section>
                            <section class="box">
                                <h2>"Notifikasi"</h2>
                                {switch("Tugas baru dan perubahan",description,"updates",prefs.updates)}
                                {switch("Pengingat tenggat","Satu hari sebelum tenggat","reminders",prefs.reminders)}
                                {switch("Komentar pribadi","","private",prefs.private)}
                                {switch("Ringkasan mingguan","Setiap Senin","weekly",prefs.weekly)}
                            </section>
                        </fieldset>
                    </form>
                    {security(ui,w)}
                </div>
            </div>
        </div>
    }.into_any()
}

fn profile(ui: Ui, w: &Workspace) -> AnyView {
    let me = &w.me;
    let name = me.name.clone();
    let photo = RwSignal::new(me.photo.clone());
    let initial = me
        .name
        .chars()
        .next()
        .map(|v| v.to_uppercase().to_string())
        .unwrap_or_default();
    let original = StoredValue::new(me.photo.clone());
    let edit = move || {
        photo.set(original.get_value());
        open("profile");
    };
    let submit = move |e: ev::SubmitEvent| {
        let f = Fields::submit(&e);
        if document()
            .query_selector("#avatar-file[aria-busy=true]")
            .ok()
            .flatten()
            .is_some()
        {
            ui.error("Tunggu unggahan selesai.");
            return;
        }
        account_action(
            ui,
            Account::Profile {
                name: f.text("name"),
                photo: photo.get_untracked(),
            },
        );
    };
    let demo = me.demo;
    view!{
        <aside class="box profile-card" aria-label="Profil saya">
            <button class="profile-photo" type="button" aria-label="Ubah foto profil" on:click=move |_|edit()>
                {avatar(me,96)}<span>{icon("edit",15)}</span>
            </button>
            <h2>{me.name.clone()}</h2>
            <p class="muted">{me.login.clone()}</p>
            {chip(if me.teacher(){"Guru"}else{"Siswa"},"info")}
            <button class="btn text" on:click=move |_|edit()>"Edit profil"</button>
        </aside>
        <Modal id="profile" title="Edit profil">
            <form on:submit=submit>
                <div class="stack">
                    <div class="row profile-edit">
                        <span class="avatar" aria-hidden="true" style="--size:68px;--color:#0b57d0">
                            {move ||if photo.get().is_empty(){initial.clone().into_any()}else{view!{<img src=format!("/berkas/{}",photo.get()) alt=""/>}.into_any()}}
                        </span>
                        <div>
                            <div class="actions">
                                <button type="button" class="link" on:click=move |_|choose_file("avatar-file")>"Pilih foto"</button>
                                <button type="button" class="link red" hidden=move ||photo.get().is_empty() on:click=move |_|photo.set(String::new())>"Hapus foto"</button>
                            </div>
                            <small>"JPG, PNG, atau WebP hingga 5 MB."</small>
                        </div>
                    </div>
                    {upload_input("avatar-file",0,false,move |files|{if let Some(f)=files.first(){photo.set(f.key.clone());}})}
                    {demo.then(||view!{<small>"Perubahan pada akun demo terlihat oleh pengguna demo lain. Gunakan data contoh."</small>})}
                    <Field label="Nama lengkap" name="name" required=true max=90 value=name/>
                </div>
                {actions("Simpan profil",false)}
            </form>
        </Modal>
    }.into_any()
}

fn security(ui: Ui, w: &Workspace) -> AnyView {
    let mfa = w.mfa;
    let demo = w.me.demo;
    let changed = format!(
        "Terakhir diubah {}",
        local(w.changed, w.prefs.zone).format("%d-%m-%Y")
    );
    let devices=w.devices.iter().map(|d|{
        let id=d.id;
        let browser=if d.agent.contains("Edg/"){"Edge"}else if d.agent.contains("Firefox/"){"Firefox"}
            else if d.agent.contains("Chrome/"){"Chrome"}else if d.agent.contains("Safari/"){"Safari"}else{"Peramban"};
        let system=if d.agent.contains("Windows"){"Windows"}else if d.agent.contains("Android"){"Android"}
            else if d.agent.contains("iPhone"){"iOS"}else if d.agent.contains("Macintosh"){"macOS"}
            else if d.agent.contains("Linux"){"Linux"}else{"Lainnya"};
        view!{
            <div class="option-row">
                <span><strong>{format!("{browser} · {system}")}</strong><small>{format!("Masuk {} {} · Berlaku hingga {} {}",w.label_date(d.since),w.label_time(d.since),w.label_date(d.expires),w.label_time(d.expires))}</small></span>
                {if d.current{chip("Perangkat ini","info")}else{view!{
                    <button class="btn text" on:click=move |_|account_action(ui,Account::Revoke{session:id})>"Keluar"</button>
                }.into_any()}}
            </div>
        }
    }).collect_view();
    let logout = move |_| {
        ui.confirm(
            "Keluar dari semua perangkat?",
            "Sesi saat ini juga akan diakhiri. Anda perlu masuk kembali.",
            "Keluar semua",
            true,
            move || {
                if ui.busy.get_untracked() {
                    return;
                }
                ui.busy.set(true);
                spawn_local(async move {
                    match api::account(Account::Revoke { session: 0 }).await {
                        Ok(_) => redirect("/"),
                        Err(e) => ui.error(e),
                    }
                    ui.busy.try_set(false);
                });
            },
        )
    };
    let password = move |e: ev::SubmitEvent| {
        let form = Fields::submit(&e);
        let old = form.text("old");
        let new = form.text("new");
        if new != form.text("confirm") {
            ui.error("Konfirmasi kata sandi tidak cocok.");
            return;
        }
        account_action(ui, Account::ChangePassword { old, new });
    };
    let secret = RwSignal::new(String::new());
    let verify = move |e: ev::SubmitEvent| {
        let form = Fields::submit(&e);
        let password = form.text("password");
        let otp = form.text("otp");
        if mfa {
            account_action(ui, Account::DisableMfa { password, otp });
        } else if secret.get_untracked().is_empty() {
            ui.busy.set(true);
            spawn_local(async move {
                let result = api::account(Account::SetupMfa { password }).await;
                ui.busy.try_set(false);
                if secret.is_disposed() {
                    return;
                }
                match result {
                    Ok(data) => {
                        if let Ok(Some(el)) = document().query_selector("#mfa .form-error") {
                            el.set_text_content(None);
                        }
                        secret.set(data.value);
                    }
                    Err(e) => ui.error(e),
                }
            });
        } else {
            account_action(ui, Account::ConfirmMfa { otp });
        }
    };
    let status = format!("{} perangkat masuk", w.devices.len());
    view!{
        <section class="box security">
            <h2>"Keamanan"</h2>
            <div class="option-row">
                <span><strong>"Kata sandi"</strong><small>{if demo{"Akun demo".to_string()}else{changed}}</small></span>
                <button class="btn text" disabled=demo on:click=move |_|open("password")>"Ubah"</button>
            </div>
            <hr/>
            <div class="option-row">
                <span><strong>"Verifikasi dua langkah"</strong><small>"Melindungi akun Anda"</small></span>
                <button class="btn text" disabled=demo on:click=move |_|{secret.set(String::new());open("mfa");}>
                    {if mfa{chip("Aktif","success")}else{"Aktifkan".into_any()}}
                </button>
            </div>
            <hr/>
            <div class="option-row">
                <span><strong>"Perangkat"</strong><small>{status}</small></span>
                <button class="btn text" on:click=move |_|open("devices")>"Kelola"</button>
            </div>
            {demo.then(||view!{<small>"Pengamanan akun hanya dapat diubah pada akun pribadi."</small>})}
        </section>
        <Modal id="devices" title="Perangkat yang masuk">
            {devices}
            <div class="actions end">
                {(!demo).then(||view!{<button class="btn text red" on:click=logout>"Keluar dari semua perangkat"</button>})}
                <button class="btn primary" on:click=move |_|close()>"Tutup"</button>
            </div>
        </Modal>
        <Modal id="password" title="Ubah kata sandi">
            <form on:submit=password data-sensitive="true">
                <div class="stack">
                    <Field label="Kata sandi lama" name="old" kind="password" max=128 required=true autocomplete="current-password"/>
                    <Field label="Kata sandi baru" name="new" kind="password" max=128 required=true autocomplete="new-password"/>
                    <Field label="Konfirmasi kata sandi baru" name="confirm" kind="password" max=128 required=true autocomplete="new-password"/>
                    <small>"Gunakan minimal 8 karakter. Perangkat lain akan keluar saat kata sandi diganti."</small>
                </div>
                {actions("Ubah kata sandi",false)}
            </form>
        </Modal>
        <Modal id="mfa" title="Verifikasi dua langkah">
            <form on:submit=verify data-sensitive="true">
                <div class="stack">
                    <label class="field" hidden=move ||!secret.get().is_empty()>
                        <span>"Kata sandi"</span>
                        <input type="password" name="password" maxlength=128 autocomplete="current-password" required=move ||secret.get().is_empty()/>
                    </label>
                    <div hidden=move ||secret.get().is_empty()>
                        <p>"Tambahkan akun Sea Learning di aplikasi autentikator. Masukkan kunci berikut sebagai kunci berbasis waktu, lalu ketik kode enam digit."</p>
                        <code class="recovery-code">{move ||secret.get()}</code>
                    </div>
                    <label class="field" hidden=move ||!mfa && secret.get().is_empty()>
                        <span>"Kode verifikasi"</span>
                        <input type="text" autocomplete="one-time-code" pattern="[0-9]{6}" inputmode="numeric" maxlength=6 name="otp" required=move ||mfa || !secret.get().is_empty()/>
                    </label>
                </div>
                <div class="actions end">
                    <button type="button" class="btn text" on:click=move |_|{secret.set(String::new());close();}>"Batal"</button>
                    <button class="btn primary" disabled=move ||ui.busy.get()>{move ||if mfa{"Nonaktifkan"}else if secret.get().is_empty(){"Siapkan aplikasi"}else{"Konfirmasi kode"}}</button>
                </div>
            </form>
        </Modal>
    }.into_any()
}
