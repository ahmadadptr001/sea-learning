use crate::{api, components::*, model::*};
use leptos::{ev, prelude::*, task::spawn_local};
use leptos_meta::Title;
use leptos_router::hooks::{use_location, use_query_map};

fn destination(role: Role) -> &'static str {
    if role == Role::Guru {
        "/dashboard"
    } else {
        "/dashboard/tugas"
    }
}

pub fn demo(role: Role) {
    spawn_local(async move {
        match api::account(Account::Demo { role }).await {
            Ok(_) => redirect(destination(role)),
            Err(e) => {
                if !show_error(&e) {
                    redirect("/masuk");
                }
            }
        }
    });
}

#[component]
pub fn DemoDialog() -> impl IntoView {
    let available = Resource::new_blocking(|| (), |_| api::has_demo());
    view! {
        <Modal id="demo" title="Coba Sea Learning">
            <Suspense fallback=||view!{<p>"Menyiapkan demo…"</p>}>
                {move || available.get().map(|result| if result.unwrap_or(false){
                    view!{
                        <p>"Pilih peran untuk menjelajahi kelas contoh. Anda bisa berganti peran dari menu profil."</p>
                        <div class="demo-list">
                            <button on:click=move |_|demo(Role::Guru)>{circle("task",COLORS[0])}<span><strong>"Demo guru"</strong><small>"Bu Ratna · Kelola kelas dan nilai tugas"</small></span>{icon("right",20)}</button>
                            <button on:click=move |_|demo(Role::Siswa)>{circle("user",COLORS[1])}<span><strong>"Demo siswa"</strong><small>"Rani Wijaya · Baca materi dan serahkan tugas"</small></span>{icon("right",20)}</button>
                        </div>
                        <small>"Data demo dibagikan dengan pengguna demo lain. Gunakan berkas contoh saja."</small>
                    }.into_any()
                } else {
                    view!{<p>"Pelajari alur kelas lewat panduan interaktif."</p><div class="actions">
                        <a class="btn tonal" href="/bantuan/guru">"Panduan guru"</a><a class="btn outline" href="/bantuan/siswa">"Panduan siswa"</a></div>}.into_any()
                })}
            </Suspense>
            <div class="actions end"><button class="btn text" on:click=move |_|close()>"Batal"</button></div>
        </Modal>
    }
}

fn valid_identity(login: &str) -> bool {
    let phone = login.strip_prefix('+').unwrap_or(login);
    ((8..=15).contains(&phone.len()) && phone.bytes().all(|c| c.is_ascii_digit()))
        || (!login.chars().any(char::is_whitespace)
            && login.split_once('@').is_some_and(|(n, d)| {
                !n.is_empty()
                    && !d.contains('@')
                    && d.contains('.')
                    && !d.starts_with('.')
                    && !d.ends_with('.')
            }))
}

// Generate only in this browser, after hydration. Never serialize the suggestion
// into the page or persist it in web storage.
fn strong_password() -> Option<String> {
    const CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@";
    let crypto = window().crypto().ok()?;
    let mut sample = [0u8; 20];
    loop {
        crypto.get_random_values_with_u8_array(&mut sample).ok()?;
        let mut kinds = 0;
        let value: String = sample
            .iter()
            .map(|byte| {
                let i = (byte & 63) as usize;
                kinds |= match i {
                    0..=25 => 1,
                    26..=51 => 2,
                    52..=61 => 4,
                    _ => 8,
                };
                CHARS[i] as char
            })
            .collect();
        if kinds == 15 {
            return Some(value);
        }
    }
}

#[component]
fn PasswordField(register: bool, recovery: bool) -> impl IntoView {
    let field = NodeRef::<leptos::html::Input>::new();
    let suggested = RwSignal::new(false);
    let visible = RwSignal::new(false);
    let message = RwSignal::new("");
    let suggest = move || {
        if let (Some(input), Some(value)) = (field.get_untracked(), strong_password()) {
            input.set_value(&value);
            suggested.set(true);
            message.set("");
        } else {
            message.set("Masukkan sandi sendiri. Saran sandi tidak tersedia di peramban ini.");
        }
    };
    Effect::new(move |_| {
        if register && field.get().is_some_and(|i| i.value().is_empty()) {
            suggest();
        }
    });
    let toggle = move |_| {
        message.set("");
        if suggested.get_untracked() {
            if let Some(input) = field.get_untracked() {
                input.set_value("");
                let _ = input.focus();
            }
            suggested.set(false);
        } else {
            suggest();
        }
    };
    let copy = move |_| {
        let Some(input) = field.get_untracked() else {
            return;
        };
        if window().is_secure_context() {
            let promise = window().navigator().clipboard().write_text(&input.value());
            spawn_local(async move {
                let ok = wasm_bindgen_futures::JsFuture::from(promise).await.is_ok();
                message.try_set(if ok {
                    "Sandi disalin. Simpan di tempat aman."
                } else {
                    "Tampilkan sandi untuk menyalinnya secara manual."
                });
            });
        } else {
            visible.set(true);
            input.select();
            message.set("Salin sandi yang dipilih.");
        }
    };
    view! {
        <div class="field password-field">
            <span><label for="account-password">{if recovery {"Kata sandi baru"}else{"Kata sandi"}}</label></span>
            <input id="account-password" node_ref=field name="password" type=move ||if visible.get(){"text"}else{"password"}
                autocomplete=if register || recovery {"new-password"}else{"current-password"}
                required minlength="8" maxlength="128" on:input=move |_|{suggested.set(false);message.set("");}/>
            <button type="button" class="ib" aria-label=move ||if visible.get(){"Sembunyikan kata sandi"}else{"Tampilkan kata sandi"}
                aria-pressed=move ||visible.get().to_string() on:click=move |_|visible.update(|v|*v = !*v)>{icon("eye",20)}</button>
        </div>
        {register.then(||view!{
            <div class="password-choice">
                <small aria-live="polite">{move ||if !message.get().is_empty(){message.get()}else if suggested.get(){"Sandi kuat terisi otomatis. Simpan sebelum mendaftar."}else{"Gunakan minimal 8 karakter."}}</small>
                <div class="actions">
                    <button type="button" class="link" hidden=move ||!suggested.get() on:click=copy>{icon("copy",16)}"Salin sandi"</button>
                    <button type="button" class="link" on:click=toggle>{move ||if suggested.get(){"Pakai sandi sendiri"}else{"Gunakan sandi kuat"}}</button>
                </div>
            </div>
        })}
        {recovery.then(||view!{<small class="hint">"Gunakan minimal 8 karakter."</small>})}
    }
}

#[component]
pub fn LoginPage() -> impl IntoView {
    let path = use_location().pathname.get_untracked();
    let query = use_query_map();
    let after = query
        .with_untracked(|q| q.get("lanjut"))
        .filter(|s| s.starts_with("/dashboard/") && !s.contains('\\'));
    let suffix = after
        .as_ref()
        .map(|p| {
            format!(
                "?lanjut={}",
                url::form_urlencoded::byte_serialize(p.as_bytes()).collect::<String>()
            )
        })
        .unwrap_or_default();
    let after = StoredValue::new(after);
    let register = path == "/daftar";
    let recovery = path == "/pemulihan";
    let title = if register {
        "Buat akun"
    } else if recovery {
        "Pulihkan akun"
    } else {
        "Masuk"
    };
    let sub = if recovery {
        "Gunakan kode pemulihan dari saat mendaftar."
    } else if register {
        "Buat akun Sea Learning Anda"
    } else {
        "Gunakan akun Sea Learning Anda"
    };
    let joining = after.with_value(|s| {
        s.as_deref()
            .is_some_and(|path| path.starts_with("/dashboard/gabung/"))
    });
    let role = RwSignal::new(
        if joining || query.with_untracked(|q| q.get("peran")).as_deref() == Some("siswa") {
            Role::Siswa
        } else {
            Role::Guru
        },
    );
    let verify = RwSignal::new(false);
    let form_id = if register {
        "sign-up"
    } else if recovery {
        "reset-password"
    } else {
        "sign-in"
    };
    let action_url = path.clone();
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    // The SSR button is enabled by the early submit guard or by hydration,
    // whichever loads first. A native POST to the page is never a login.
    let interactive = RwSignal::new(false);
    Effect::new(move |_| interactive.set(true));
    let code = RwSignal::new(String::new());
    let next = move || {
        after
            .get_value()
            .unwrap_or_else(|| destination(role.get_untracked()).into())
    };
    let submit = move |ev: ev::SubmitEvent| {
        let fields = Fields::submit(&ev);
        error.set(String::new());
        if busy.get_untracked() {
            return;
        }
        let login = fields.text("login").trim().to_string();
        if !valid_identity(&login) {
            error.set("Masukkan email atau nomor telepon yang valid.".into());
            return;
        }
        let password = fields.text("password");
        if password.is_empty() {
            error.set("Masukkan kata sandi Anda.".into());
            return;
        }
        let action = if register {
            let selected = match fields.text("role").as_str() {
                "Guru" => Role::Guru,
                "Siswa" => Role::Siswa,
                _ => {
                    error.set("Pilih peran untuk mendaftar.".into());
                    return;
                }
            };
            Account::Register {
                name: fields.text("name"),
                login,
                password,
                role: selected,
            }
        } else if recovery {
            Account::Recover {
                login,
                code: fields.text("recovery"),
                password,
            }
        } else {
            Account::Login {
                login,
                password,
                otp: if verify.get_untracked() {
                    fields.text("otp")
                } else {
                    String::new()
                },
                remember: fields.on("remember"),
            }
        };
        busy.set(true);
        spawn_local(async move {
            let result = api::account(action).await;
            if busy.is_disposed() {
                return;
            }
            busy.set(false);
            match result {
                Ok(data) if data.value == "otp" => {
                    verify.set(true);
                    request_animation_frame(move || {
                        use leptos::wasm_bindgen::JsCast;
                        if let Some(el) = document().get_element_by_id("login-otp") {
                            let _ = el.unchecked_into::<web_sys::HtmlInputElement>().focus();
                        }
                    });
                }
                Ok(data) => {
                    if let Some(actual) = data.role {
                        role.set(actual);
                    }
                    if register || recovery {
                        code.set(data.value);
                    } else {
                        redirect(&next());
                    }
                }
                Err(e) => error.set(e),
            }
        });
    };
    let alternative = if register || recovery {
        format!("/masuk{suffix}")
    } else {
        format!("/daftar{suffix}")
    };
    let reset = format!("/pemulihan{suffix}");
    let forgot = reset.clone();
    view! {
        <Title text=format!("{title} · Sea Learning")/>
        <main class="login">
            {user_cursor(|| "Tamu".into())}
            <div class="login-wrap">
                <section class="login-box">
                    {brand(false)}
                    <h1>{move ||if code.get().is_empty(){title}else{"Simpan kode pemulihan"}}</h1>
                    <div hidden=move ||code.get().is_empty()>
                        <p>"Simpan kode ini di tempat aman. Kode hanya ditampilkan sekali dan dibutuhkan jika Anda lupa kata sandi."</p>
                        <code class="recovery-code">{move ||code.get()}</code>
                        <div class="actions end"><button class="btn primary" on:click=move |_|redirect(&next())>"Lanjutkan"</button></div>
                    </div>
                    {move ||code.get().is_empty().then(||view!{
                    <form id=form_id method="post" action=action_url.clone() autocomplete="on" novalidate=true on:submit=submit
                        on:input=move |ev|{
                            if event_target::<web_sys::Element>(&ev).get_attribute("name").is_some_and(|name| matches!(name.as_str(),"login"|"password")){
                                verify.set(false);
                                error.set(String::new());
                            }
                        }>
                        <p>{sub}</p>
                        {joining.then(||view!{<p class="join-note">"Gunakan akun siswa untuk melanjutkan ke kelas yang dibagikan."</p>})}
                        <div class="login-fields">
                            {register.then(||view!{<Field name="name" label="Nama lengkap" max=90 autocomplete="name" required=true/>})}
                            <label class="field" for="username">
                                <span>"Email atau nomor telepon"</span>
                                <input id="username" type="text" name="login" autocomplete="username" autocapitalize="none" spellcheck="false"
                                    placeholder="nama@sekolah.id" maxlength="254" required/>
                            </label>
                            {recovery.then(||view!{<Field label="Kode pemulihan" name="recovery" required=true/>})}
                            <PasswordField register=register recovery=recovery/>
                            {move || verify.get().then(||view!{
                                <label class="field" for="login-otp"><span>"Kode verifikasi dua langkah"</span>
                                    <input id="login-otp" name="otp" autocomplete="one-time-code" inputmode="numeric" maxlength="6" required/>
                                </label>
                            })}
                        </div>
                        <div class="form-error" role="alert">{move ||error.get()}</div>
                        {(!recovery && !register).then(||view!{
                            <label class="remember-session">
                                <input type="checkbox" name="remember" checked/>
                                <span>"Tetap masuk selama 30 hari"<small>"Hapus centang jika memakai perangkat bersama."</small></span>
                            </label>
                            <div class="login-help">
                                <button type="button" class="link" on:click=move |_|open("forgot")>"Lupa email?"</button>
                                <a class="link" href=reset.clone()>"Lupa kata sandi?"</a>
                            </div>
                        })}
                        {register.then(||view!{
                            <fieldset class="roles">
                                <legend>"Saya mendaftar sebagai"</legend>
                                <div>
                                    {[(Role::Guru,"Guru","Mengelola kelas"),(Role::Siswa,"Siswa","Mengikuti kelas")].into_iter().map(|(r,n,desc)|view!{
                                        <label>
                                            <input class="sr" type="radio" name="role" value=n checked=role.get_untracked()==r required/>
                                            <strong>{n}</strong><small>{desc}</small>
                                        </label>
                                    }).collect_view()}
                                </div>
                            </fieldset>
                        })}
                        <small class="auth-wait" role="status">"Menyiapkan formulir…"</small>
                        <div class="actions end">
                            <a class="btn text" href=alternative.clone()>{if register || recovery {"Masuk"}else{"Buat akun"}}</a>
                            <button type="submit" class="btn primary" disabled=move ||!interactive.get() || busy.get()>{move ||if busy.get() {"Memproses…"}else if recovery {"Pulihkan"}else if register {"Daftar"}else{"Masuk"}}</button>
                        </div>
                    </form>
                    })}
                </section>
                <footer class="login-footer">
                    <span>"Bahasa Indonesia"</span><a href="/bantuan">"Bantuan"</a><a href="/privasi">"Privasi"</a><a href="/ketentuan">"Ketentuan"</a>
                </footer>
            </div>
            <Modal id="forgot" title="Lupa email?">
                <p>"Jika Anda mendaftar dengan nomor telepon, gunakan nomor tersebut untuk masuk. Jika memakai email sekolah, minta guru memeriksa alamat yang tercatat di daftar anggota kelas."</p>
                <div class="actions end"><button class="btn text" on:click=move |_|close()>"Tutup"</button><a class="btn primary" href=forgot>"Pulihkan akun"</a></div>
            </Modal>
        </main>
    }
}
