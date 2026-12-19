use crate::{
    api,
    components::{avatar, close, empty, icon, open, redirect, Ui},
    model::*,
};
use leptos::{prelude::*, task::spawn_local};
use leptos_router::components::Redirect;

/// Allow pasting a shared URL without ever following an untrusted URL.
pub fn join_code(text: &str) -> Option<String> {
    let raw = text.trim().trim_end_matches('/');
    let code = if let Ok(url) = url::Url::parse(raw) {
        if !matches!(url.scheme(), "http" | "https") {
            return None;
        }
        url.path()
            .trim_end_matches('/')
            .strip_prefix("/dashboard/gabung/")?
            .to_owned()
    } else {
        raw.strip_prefix("/dashboard/gabung/")
            .unwrap_or(raw)
            .to_owned()
    };
    ((5..=8).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_alphanumeric()))
        .then_some(code)
}

pub fn share_button(ui: Ui, c: &Class, compact: bool) -> AnyView {
    if c.archived || !c.info.join || c.code.is_empty() {
        return ().into_any();
    }
    let code = c.code.clone();
    let title = c.title(false);
    view!{
        <button type="button" class=if compact{"share-class ib"}else{"share-class link"}
            title="Bagikan tautan kelas" aria-label=format!("Bagikan tautan kelas {title}")
            on:click=move |_|{
                let origin=ui.origin();
                ui.sharing.set((title.clone(),format!("{origin}/dashboard/gabung/{code}")));
                if let Some(el)=document().get_element_by_id("share-result"){el.set_text_content(None);}
                open("share-class");
            }>
            {icon("share",if compact{20}else{18})}
            {(!compact).then_some("Bagikan tautan kelas")}
        </button>
    }.into_any()
}

pub fn share_dialog(ui: Ui) -> impl IntoView {
    let native = RwSignal::new(false);
    Effect::new(move |_| {
        let navigator = window().navigator();
        native.set(web_sys::js_sys::Reflect::has(&navigator, &"share".into()).unwrap_or(false));
    });
    view! {
        <dialog id="share-class" class="modal" aria-labelledby="share-label">
            <h2 id="share-label">"Bagikan tautan kelas"</h2>
            <h3>{move ||ui.sharing.get().0}</h3>
            <p>"Siswa cukup membuka tautan ini, masuk atau membuat akun, lalu memilih Gabung kelas."</p>
            <label class="field"><span>"Tautan kelas"</span>
                <input type="text" id="join-url" readonly prop:value=move ||ui.sharing.get().1
                    on:click=move |ev|{event_target::<web_sys::HtmlInputElement>(&ev).select();}/>
            </label>
            <small>"Tautan lama tidak berlaku lagi setelah kode diatur ulang. Menonaktifkan kode juga menonaktifkan tautan."</small>
            {ui.data.with_untracked(|w|w.me.demo).then(||view!{<small class="hint">"Kelas contoh ini hanya bisa diikuti dengan akun demo siswa."</small>})}
            <p id="share-result" role="status" class="blue"></p>
            <div class="actions end">
                <button class="btn text" on:click=move |_|close()>"Tutup"</button>
                <button class="btn outline" type="button" hidden=move ||!native.get() data-share="native">{icon("share",18)}"Bagikan"</button>
                <button class="btn primary" type="button" data-share="copy">{icon("copy",18)}"Salin tautan"</button>
            </div>
        </dialog>
    }
}

pub fn join_link(ui: Ui, w: &Workspace, raw: &str) -> AnyView {
    let Some(code) = join_code(raw) else {
        return empty(
            "Tautan tidak valid",
            "Minta tautan kelas terbaru kepada guru.",
        )
        .into_any();
    };
    if let Some(c) = w
        .active()
        .find(|c| c.info.join && c.code.eq_ignore_ascii_case(&code))
    {
        return view! {<Redirect path=c.href("")/>}.into_any();
    }
    let key = StoredValue::new(code.clone());
    let preview = RwSignal::new(None::<api::Reply>);
    Effect::new(move |_| {
        let code = key.get_value();
        spawn_local(async move {
            let result = api::change(Command::PreviewJoin { code }).await;
            preview.try_set(Some(result));
        });
    });
    let student = !w.me.teacher();
    let join = move |_| {
        let code = key.get_value();
        if ui.busy.get_untracked() {
            return;
        }
        ui.busy.set(true);
        spawn_local(async move {
            let result = api::change(Command::Join { code }).await;
            let to = result
                .as_ref()
                .ok()
                .map(|v| format!("/dashboard/kelas/{}", v.id));
            ui.finish(result, to, None).await;
        });
    };
    let change = move |_| {
        let go = format!("/masuk?lanjut=/dashboard/gabung/{code}");
        spawn_local(async move {
            match api::account(Account::Logout).await {
                Ok(_) => redirect(&go),
                Err(e) => ui.error(e),
            }
        });
    };
    view!{
        <div class="join-link">
            <span class="circle">{icon("user",23)}</span>
            {move ||match preview.get(){
                Some(Ok(data))=>view!{
                    <h1>{data.value}</h1>
                    <p class="muted">{format!("Guru · {}",data.message)}</p>
                }.into_any(),
                Some(Err(reason))=>view!{
                    <h1>"Kelas tidak tersedia"</h1>
                    <p>{reason}". Pastikan akun Anda sesuai atau minta tautan baru kepada guru."</p>
                }.into_any(),
                None=>view!{<p role="status">"Memeriksa tautan…"</p>}.into_any(),
            }}
            <div class="row join-account">{avatar(&w.me,40)}<div class="grow"><strong>{w.me.name.clone()}</strong><small>{w.me.login.clone()}</small></div>
                <button class="link" on:click=change>"Ganti akun"</button>
            </div>
            {(!student).then(||view!{<p>"Tautan kelas ini untuk siswa. Guru pendamping memerlukan undangan dari pemilik kelas."</p>})}
            <div class="actions">
                <a class="btn text" href="/dashboard">"Kembali ke beranda"</a>
                {student.then(||view!{
                    <button class="btn primary" on:click=join disabled=move ||ui.busy.get()||!matches!(preview.get(),Some(Ok(_)))>"Gabung kelas"</button>
                })}
            </div>
        </div>
    }.into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_class_paths_links_and_plain_codes() {
        for value in [
            " ab1234 ",
            "/dashboard/gabung/ab1234/",
            "https://kelas.example.org/dashboard/gabung/ab1234?asal=grup",
        ] {
            assert_eq!(join_code(value).as_deref(), Some("ab1234"));
        }
        for value in [
            "ab",
            "ab 1234",
            "/dashboard/kelas/ab1234",
            "ftp://host/dashboard/gabung/ab1234",
            "https://example.org/ab1234",
        ] {
            assert_eq!(join_code(value), None);
        }
    }
}
