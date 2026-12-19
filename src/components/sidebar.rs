use crate::{components::*, model::*};
use leptos::{prelude::*, task::spawn_local};
use std::{collections::BTreeMap, sync::Arc};

pub fn sidebar(ui: Ui, w: &Workspace, page: &str, class: Option<Id>) -> AnyView {
    let teacher = w.me.teacher();
    let item = |slug: &str, name: &'static str, symbol: &str, badge: Option<usize>| {
        let selected = page == slug;
        let href = if slug.is_empty() {
            "/dashboard".to_string()
        } else {
            format!("/dashboard/{slug}")
        };
        view! {
            <a href=href class="side-item" aria-label=badge.filter(|v|*v!=0).map_or_else(||name.to_owned(),|n|format!("{name} {n}")) title=name aria-current=selected.then_some("page")>
                {icon(symbol,22)}<span class="side-text">{name}</span>" "
                {badge.filter(|v|*v>0).map(|n|view!{<span class="count">{n}</span>})}
            </a>
        }
    };
    let classes = class_links(ui, w, class);
    view!{
        <button class="scrim" type="button" tabindex="-1" aria-label="Tutup navigasi" on:click=move |_|ui.close_drawer()></button>
        <aside class="sidebar" id="sidebar" aria-label="Menu ruang kelas" role=move ||ui.drawer.get().then_some("dialog") aria-modal=move ||ui.drawer.get().then_some("true")>
            <button class="ib close-drawer" aria-label="Tutup menu" on:click=move |_|ui.close_drawer()>{icon("close",20)}</button>
            <nav aria-label="Navigasi utama" on:click=move |_|ui.drawer.set(false)>
                {item("","Beranda","home",None)}
                {item("kalender","Kalender","calendar",None)}
                {if teacher {
                    view!{<h2>"Mengajar"</h2>{item("perlu-dinilai","Perlu dinilai","task",Some(w.pending()))}}.into_any()
                }else{
                    view!{{item("tugas","Tugas saya","task",Some(w.pending()))}{item("nilai","Nilai saya","check",None)}}.into_any()
                }}
                <h2>{if teacher {"Kelas"}else{"Terdaftar"}}</h2>
                {classes}
                {w.active().next().is_none().then(||view!{
                    <button type="button" class="side-item blue" aria-label=if teacher {"Buat kelas"}else{"Gabung kelas"} on:click=move |_|open("join-create")>
                        {icon("plus",20)}<span class="side-text">{if teacher {"Buat kelas"}else{"Gabung kelas"}}</span>
                    </button>
                })}
                <hr/>
                {item("arsip","Arsip","archive",None)}
                {item("pengaturan","Setelan","settings",None)}
            </nav>
        </aside>
    }.into_any()
}

fn class_links(ui: Ui, w: &Workspace, current: Option<Id>) -> AnyView {
    let mut links = BTreeMap::new();
    let mut ids = Vec::new();
    for c in w
        .classes
        .iter()
        .filter(|c| !c.archived || c.info.show_archive)
    {
        let name = if w.me.teacher() {
            c.title(true)
        } else {
            c.info.name.clone()
        };
        let initial = name
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();
        let color = if c.archived { "#656966" } else { c.color() };
        let text = if c.archived {
            format!("{name} · Arsip")
        } else {
            name
        };
        links.insert(c.id, (text, initial, color.to_owned(), c.href("")));
        ids.push(c.id);
    }
    let positions = w
        .prefs
        .sidebar_order
        .iter()
        .enumerate()
        .map(|(i, id)| (*id, i))
        .collect::<BTreeMap<_, _>>();
    ids.sort_by_key(|id| positions.get(id).copied().unwrap_or(usize::MAX));
    let sortable = ids.len() > 1;
    let order = RwSignal::new(ids);
    let saving = RwSignal::new(false);
    let change = move |event| {
        let Ok(next) = serde_json::from_str::<Vec<Id>>(&event_target_value(&event)) else {
            return;
        };
        if saving.get_untracked() || ui.busy.get_untracked() {
            return;
        }
        let previous = order.get_untracked();
        if next == previous {
            return;
        }
        // A membership change can invalidate a drag before it is released.
        let mut expected = previous.clone();
        let mut received = next.clone();
        expected.sort_unstable();
        received.sort_unstable();
        if expected != received {
            return;
        }
        saving.set(true);
        order.set(next.clone());
        spawn_local(async move {
            match crate::api::account(Account::SidebarOrder(next.clone())).await {
                Ok(_) => {
                    // Don't remount a page with an unsaved task or a document open.
                    ui.data
                        .try_update_untracked(|w| Arc::make_mut(w).prefs.sidebar_order = next);
                    ui.toast("Urutan kelas disimpan");
                }
                Err(message) => {
                    order.try_set(previous);
                    ui.error(message);
                }
            }
            saving.try_set(false);
        });
    };
    view!{
        <div class="class-order" class:sortable=sortable aria-busy=move ||saving.get().to_string()>
            {sortable.then(||view!{
                <span class="sr" id="class-sort-help">"Seret kelas atau tekan Alt dan panah atas atau bawah untuk mengubah urutan."</span>
                <input type="hidden" class="order-value" on:change=change/>
            })}
            <For each=move ||order.get() key=|id| *id let:id>
                {let (text,initial,color,href) = links[&id].clone();
                view!{
                    <a class="side-item class-item" data-class-id=id draggable="false"
                        style=format!("--class-color:{color}")
                        title=text.clone() aria-label=text.clone() href=href
                        aria-describedby=sortable.then_some("class-sort-help")
                        aria-keyshortcuts=sortable.then_some("Alt+ArrowUp Alt+ArrowDown")
                        aria-current=(current==Some(id)).then_some("page")>
                        <span aria-hidden="true" class="class-avatar" data-initial=initial></span>
                        <span class="side-text cut">{text.clone()}</span>
                        {sortable.then(||view!{<span class="class-grab" aria-hidden="true">{icon("grip",18)}</span>})}
                    </a>
                }}
            </For>
        </div>
    }.into_any()
}

pub fn tabs(ui: Ui, w: &Workspace, c: &Class, active: &str) -> AnyView {
    let links = [
        ("aliran", "Aliran"),
        ("materi", "Materi"),
        ("tugas", "Tugas"),
        ("orang", "Orang"),
        ("nilai", "Nilai"),
    ];
    let code = c.code.clone();
    let items = links
        .into_iter()
        .map(|(slug, label)| {
            view! {
                <a href=c.href(slug) aria-current=(active==slug).then_some("page")>{label}</a>
            }
        })
        .collect_view();
    view!{
        <div class="tabs">
            <nav aria-label="Halaman kelas">{items}</nav>
            <div class="row">
                {class_menu(ui,w,c,false)}
                {(c.owner==w.me.id && !c.archived).then(||icon_link("settings","Setelan kelas",c.href("setelan")))}
                {(!code.is_empty() && !c.archived).then(||{
                    let display=format!("Kode kelas · {code}");
                    view!{<button class="btn line class-code" aria-label=format!("Salin kode kelas {code}") title="Salin kode kelas"
                        on:click=move |_|ui.copy(code.clone())><span>{display}</span>{icon("copy",17)}</button>}
                })}
            </div>
        </div>
        {c.archived.then(||view!{<div class="archived-strip">{icon("archive",18)}"Kelas diarsipkan · Hanya baca"<a class="link" href="/dashboard/arsip">"Buka arsip"</a></div>})}
    }.into_any()
}
