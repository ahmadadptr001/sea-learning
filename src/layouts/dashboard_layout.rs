use crate::{api, components::*, model::*};
use leptos::{prelude::*, task::spawn_local};
use leptos_router::{components::Redirect, hooks::use_location};
use std::{sync::Arc, time::Duration};

fn login_path(path: &str) -> String {
    if path == "/dashboard" {
        "/masuk".into()
    } else {
        format!(
            "/masuk?lanjut={}",
            url::form_urlencoded::byte_serialize(path.as_bytes()).collect::<String>()
        )
    }
}

#[component]
pub fn DashboardLayout() -> impl IntoView {
    let data = Resource::new_blocking(|| (), |_| api::load_workspace());
    let path = use_location().pathname;
    view! {
        <Suspense fallback=||view!{<main class="loading" aria-label="Memuat ruang kelas"><div></div><div></div><div></div></main>}>
            {move ||data.get().map(|result|match result{
                Ok(Some(w))=>view!{<Dashboard workspace=w/>}.into_any(),
                Ok(None)=>{
                    view!{<Redirect path=login_path(&path.get_untracked())/>}.into_any()
                }
                Err(_)=>view!{<div class="empty"><h1>"Ruang kelas gagal dimuat"</h1><button class="btn outline" on:click=move |_|reload()>"Coba lagi"</button></div>}.into_any(),
            })}
        </Suspense>
    }
}

#[component]
fn Dashboard(workspace: Workspace) -> impl IntoView {
    let sidebar_key = format!("sea.sidebar.{}", workspace.me.id);
    let ui = Ui::new(workspace);
    let preview = AttachmentPreview(RwSignal::new(None));
    provide_context(preview);
    watch_workspace(ui);
    let path = use_location().pathname;
    view! {
        <div class="application" data-sidebar-key=sidebar_key on:click:capture=move |ev|ui.guard_link(ev) class:dark=move ||ui.data.with(|w|w.prefs.dark) class:folded=move ||ui.folded.get() class:drawer-open=move ||ui.drawer.get() aria-busy=move ||ui.busy.get().to_string()>
            {user_cursor(move ||ui.data.with(|w|w.me.cursor_name()))}
            {move ||{
                let space=ui.data.get();
                let pathname=path.get();
                let segments=pathname.trim_matches('/').split('/').skip(1).collect::<Vec<_>>();
                route(ui,&space,&segments)
            }}
            {feedback(ui)}
            {attachment_preview(ui,preview)}
        </div>
    }
}

/// Refresh the authenticated projection when another class member changes
/// something. Never replace an active form or overwrite a newer local result.
fn watch_workspace(ui: Ui) {
    let path = use_location().pathname;
    let checking = RwSignal::new(false);
    let check = move || {
        if document().hidden()
            || checking.try_get_untracked() != Some(false)
            || ui.busy.get_untracked()
        {
            return;
        }
        let snapshot = ui.data.get_untracked();
        checking.set(true);
        spawn_local(async move {
            let result = api::workspace_since(snapshot.revision.clone()).await;
            checking.try_set(false);
            if ui.data.is_disposed()
                || ui.busy.get_untracked()
                || !ui
                    .data
                    .with_untracked(|current| Arc::ptr_eq(&snapshot, current))
            {
                return;
            }
            match result {
                Ok(WorkspaceUpdate::SignedOut) => redirect(&login_path(&path.get_untracked())),
                Ok(WorkspaceUpdate::Changed(mut next)) => {
                    if next.me.id != snapshot.me.id {
                        reload();
                        return;
                    }
                    ui.update_notices(&mut next);
                    let revoked = snapshot
                        .classes
                        .iter()
                        .any(|c| next.class(c.id).is_none_or(|n| !c.archived && n.archived));
                    if revoked {
                        ui.dismiss_class_actions();
                    } else {
                        crate::pages::calendar::dismiss_missing_agenda(&next);
                    }
                    let editing=document().query_selector(concat!(
                        "dialog[open],details.menu[open],.drawer-open,.composer,.mark-panel,",
                        "[data-dragging],.event-stack[data-open],.class-order[aria-busy=true],",
                        ".reader,.announcement.expanded,.settings-save:not([hidden]),",
                        "input:focus,textarea:focus,select:focus,.comment-form input:not(:placeholder-shown),",
                        "input[name=student]:checked,[data-pending=true],input[data-upload][aria-busy=true]"
                    )).ok().flatten().is_some();
                    if revoked || !editing {
                        ui.data.set(Arc::from(next));
                    } else {
                        ui.update_conversations(&next);
                    }
                }
                // A transient connection failure leaves the last good view intact.
                _ => {}
            }
        });
    };
    Effect::new(move |previous: Option<()>| {
        path.track();
        ui.cancel_visit();
        ui.drawer.set(false);
        if previous.is_some() {
            for panel in open_dialogs() {
                panel.close();
            }
            check();
        }
    });
    Effect::new(move |_| {
        let focus = window_event_listener(leptos::ev::focus, move |_| check());
        let interval = set_interval_with_handle(check, Duration::from_secs(30)).ok();
        on_cleanup(move || {
            focus.remove();
            if let Some(timer) = interval {
                timer.clear();
            }
        });
    });
}

fn route(ui: Ui, w: &Workspace, url: &[&str]) -> AnyView {
    use crate::{
        components::{
            navbar_dashboard::topbar,
            sidebar::{sidebar, tabs},
        },
        pages::home_dashboard::*,
    };
    let page = url.first().copied().unwrap_or("");
    let class = if page == "kelas" {
        url.get(1)
            .and_then(|s| s.parse().ok())
            .and_then(|id| w.class(id))
    } else {
        None
    };
    let tab = url.get(2).copied().unwrap_or("aliran");
    let teacher = w.me.teacher();
    if let Some(c) = class.filter(|c| teacher && !c.archived && tab == "tugas") {
        match url.get(3..).unwrap_or_default() {
            ["buat"] => return crate::pages::composer::compose(ui, w, c, None, false),
            [id, mode @ ("ubah" | "salin")] => {
                if let Some(task) = id.parse().ok().and_then(|n| c.task(n)) {
                    return crate::pages::composer::compose(ui, w, c, Some(task), *mode == "salin");
                }
                return crate::app::not_found().into_any();
            }
            _ => {}
        }
    }
    let content = match url {
        [] => home(ui, w),
        ["arsip"] => archives(ui, w),
        ["pengaturan"] => crate::pages::settings::account_settings(ui, w),
        ["profil", id] => crate::pages::profile::profile(w, id.parse().unwrap_or_default()),
        ["kalender"] | ["kalender", _] => {
            crate::pages::calendar::calendar(ui, w, url.get(1).and_then(|v| v.parse().ok()))
        }
        ["tugas"] if !teacher => crate::pages::student::tasks(w),
        ["tugas", class_id, id] if !teacher => {
            if let Some((c, t)) = class_id
                .parse()
                .ok()
                .and_then(|id| w.class(id))
                .and_then(|c| c.task(id.parse().ok()?).map(|t| (c, t)))
            {
                crate::pages::student::detail(ui, w, c, t)
            } else {
                crate::app::not_found().into_any()
            }
        }
        ["nilai"] if !teacher => crate::pages::student::grades(w),
        ["nilai", id] if !teacher => id.parse().ok().and_then(|n| w.class(n)).map_or_else(
            || crate::app::not_found().into_any(),
            |c| crate::pages::student::subject_grades(w, c),
        ),
        ["perlu-dinilai"] if teacher => review(w),
        ["undangan", token] => invite(ui, token),
        ["gabung", code] => join_link(ui, w, code),
        ["kelas", _, ..] if class.is_some() => {
            let c = class.unwrap();
            match tab {
                "aliran" => crate::pages::stream::stream(ui, w, c),
                "tugas" if !teacher && url.len() == 4 => {
                    url[3].parse().ok().and_then(|id| c.task(id)).map_or_else(
                        || crate::app::not_found().into_any(),
                        |t| crate::pages::student::detail(ui, w, c, t),
                    )
                }
                "tugas" if teacher && (4..=5).contains(&url.len()) => url[3]
                    .parse()
                    .ok()
                    .and_then(|id| c.task(id))
                    .filter(|t| t.live())
                    .map_or_else(
                        || crate::app::not_found().into_any(),
                        |t| {
                            crate::pages::grading::grading(
                                ui,
                                w,
                                c,
                                t,
                                url.get(4).and_then(|s| s.parse().ok()),
                            )
                        },
                    ),
                "tugas" if url.len() == 3 => crate::pages::tasks::list(ui, w, c),
                "nilai" if !teacher => crate::pages::student::subject_grades(w, c),
                "nilai" => crate::pages::grades::book(c, url.get(3).and_then(|id| id.parse().ok())),
                "orang" => crate::pages::people::people(
                    ui,
                    w,
                    c,
                    url.get(3).and_then(|id| id.parse().ok()),
                ),
                "setelan" if c.owner == w.me.id && !c.archived => {
                    crate::pages::settings::class_settings(ui, c)
                }
                "materi" => {
                    crate::pages::materials::studio(ui, w, c, url.get(3..).unwrap_or_default())
                }
                _ => crate::app::not_found().into_any(),
            }
        }
        _ => crate::app::not_found().into_any(),
    };
    let title = class.map(|c| c.title(false)).unwrap_or_else(|| {
        match page {
            "kalender" => "Kalender",
            "tugas" => "Tugas saya",
            "nilai" => "Nilai saya",
            "perlu-dinilai" => "Perlu dinilai",
            "arsip" => "Kelas diarsipkan",
            "pengaturan" => "Setelan akun",
            "profil" => "Profil",
            "gabung" => "Gabung kelas",
            _ => "Beranda",
        }
        .into()
    });
    view! {
        <leptos_meta::Title text=format!("{title} · Sea Learning")/>
        {topbar(ui,w,class)}
        <div class="shell">
            {sidebar(ui,w,page,class.map(|c|c.id))}
            <main class="workspace" id="utama" inert=move ||ui.drawer.get()>
                {class.map(|c|tabs(ui,w,c,tab))}
                {content}
            </main>
        </div>
    }
    .into_any()
}
