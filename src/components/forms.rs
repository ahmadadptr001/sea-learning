use super::icon;
use crate::model::*;
use leptos::{ev, prelude::*, wasm_bindgen::JsCast};
use web_sys::{FormData, HtmlDialogElement, HtmlFormElement};

pub fn dialog(id: &str) -> Option<HtmlDialogElement> {
    document().get_element_by_id(id)?.dyn_into().ok()
}
pub fn open(id: &str) {
    if let Some(d) = dialog(id) {
        if let Ok(Some(e)) = d.query_selector(".form-error") {
            e.set_text_content(None);
        }
        let _ = d.show_modal();
    }
}
pub fn close() {
    if let Some(dialog) = open_dialogs().next() {
        dialog.close();
    }
}
pub fn open_dialogs() -> impl Iterator<Item = HtmlDialogElement> {
    let dialogs = document().query_selector_all("dialog[open]").ok();
    (0..dialogs.as_ref().map_or(0, |list| list.length()))
        .rev()
        .filter_map(move |i| {
            dialogs
                .as_ref()?
                .item(i)?
                .dyn_into::<HtmlDialogElement>()
                .ok()
        })
}
pub fn redirect(url: &str) {
    let _ = window().location().set_href(url);
}
pub fn reload() {
    let _ = window().location().reload();
}
pub fn show_error(msg: &str) -> bool {
    if let Ok(Some(el)) = document().query_selector("dialog[open] .form-error") {
        el.set_text_content(Some(msg));
        el.scroll_into_view_with_bool(false);
        true
    } else {
        false
    }
}

pub struct Fields(FormData);
impl Fields {
    pub fn submit(ev: &ev::SubmitEvent) -> Self {
        ev.prevent_default();
        let form = ev.target().unwrap().unchecked_into::<HtmlFormElement>();
        Self(FormData::new_with_form(&form).unwrap())
    }
    pub fn read(id: &str) -> Option<Self> {
        let form = document()
            .get_element_by_id(id)?
            .dyn_into::<HtmlFormElement>()
            .ok()?;
        FormData::new_with_form(&form).ok().map(Self)
    }
    pub fn text(&self, key: &str) -> String {
        self.0.get(key).as_string().unwrap_or_default()
    }
    pub fn id(&self, key: &str) -> Id {
        self.text(key).parse().unwrap_or_default()
    }
    pub fn on(&self, key: &str) -> bool {
        self.0.has(key)
    }
    pub fn ids(&self, key: &str) -> Vec<Id> {
        self.0
            .get_all(key)
            .iter()
            .filter_map(|v| v.as_string()?.parse().ok())
            .collect()
    }
}

#[component]
pub fn Field(
    label: &'static str,
    name: &'static str,
    #[prop(optional, into)] value: String,
    #[prop(optional)] required: bool,
    #[prop(default = "text")] kind: &'static str,
    #[prop(default = "")] placeholder: &'static str,
    #[prop(default = "off")] autocomplete: &'static str,
    #[prop(default = 180)] max: usize,
) -> impl IntoView {
    view! {
        <label class="field"><span>{label}</span>
            <input type=kind name=name value=value required=required maxlength=max placeholder=placeholder autocomplete=autocomplete/>
        </label>
    }
}

#[component]
pub fn Modal(
    #[prop(into)] id: String,
    #[prop(into)] title: String,
    children: Children,
) -> impl IntoView {
    let key = format!("{id}-title");
    view! {
        <dialog id=id class="modal" aria-labelledby=key.clone()>
            <h2 id=key.clone()>{title}</h2>
            {children()}
            <div class="form-error" role="alert"></div>
        </dialog>
    }
}
pub fn actions(label: &'static str, danger: bool) -> impl IntoView {
    view! {
        <div class="actions end">
            <button type="button" class="btn text" on:click=move |_|close()>"Batal"</button>
            <button type="submit" class=if danger {"btn danger"}else{"btn primary"}>{label}</button>
        </div>
    }
}
pub fn switch(label: &str, desc: &str, name: &str, checked: bool) -> impl IntoView + use<> {
    view! {<label class="option-row"><span><strong>{label.to_string()}</strong><small>{desc.to_string()}</small></span>
        <input type="checkbox" class="switch" role="switch" name=name.to_string() aria-label=label.to_string() checked=checked/>
    </label>}
}
pub fn avatar(p: &Person, size: u16) -> impl IntoView + use<> {
    let initial = p
        .name
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    // Keep a member's initials the same color in every class, thread and profile.
    let color = (p.id.max(1) - 1) as usize % COLORS.len();
    let style = format!("--size:{size}px;--color:{}", COLORS[color]);
    let src = format!("/berkas/{}", p.photo);
    view! {<span class="avatar" aria-hidden="true" style=style>
        {if p.photo.is_empty() {initial.into_any()}else{view!{<img src=src alt=""/>}.into_any()}}
    </span>}
}
/// The adjacent name provides the tab stop for the same destination.
pub fn profile_photo(p: &Person, size: u16) -> AnyView {
    let photo = avatar(p, size);
    if p.id <= 0 {
        return photo.into_any();
    }
    view!{
        <a class="profile-photo" href=p.profile() tabindex="-1" aria-label=format!("Profil {}",p.name)>{photo}</a>
    }.into_any()
}

pub fn profile_name(p: &Person) -> AnyView {
    let name = p.display().to_owned();
    if p.id <= 0 {
        return name.into_any();
    }
    view!{<a class="profile-name" href=p.profile() title=format!("Lihat profil {}",p.name)>{name}</a>}.into_any()
}

pub fn circle(name: &str, color: &str) -> impl IntoView + use<> {
    view! {<span class="circle" style:background-color=color.to_string()>{icon(name,20)}</span>}
}
pub fn chip(label: impl Into<String>, tone: &str) -> AnyView {
    let label = label.into();
    view! {<span class=format!("chip {tone}")>{label}</span>}.into_any()
}

pub fn empty(title: &str, detail: &str) -> impl IntoView + use<> {
    view! {<div class="empty"><span>{icon("folder",38)}</span><h2>{title.to_string()}</h2><p>{detail.to_string()}</p></div>}
}

pub fn icon_button(name: &str, label: &str, action: impl Fn() + 'static) -> impl IntoView {
    view! {<button type="button" class="ib" title=label.to_string() aria-label=label.to_string()
    on:click=move |_|action()>{icon(name,21)}</button>}
}
pub fn icon_link(name: &str, label: &str, href: String) -> impl IntoView + use<> {
    view! {<a class="ib" title=label.to_string() aria-label=label.to_string() href=href>{icon(name,21)}</a>}
}
pub fn download(file: &Attachment) -> impl IntoView + use<> {
    view! {<a class="ib" href=file.download() download=file.name.clone() rel="external" aria-label="Unduh" title="Unduh">{icon("download",21)}</a>}
}
pub fn class_fields(info: &Settings) -> impl IntoView + use<> {
    view! {
        <Field label="Nama kelas *" name="name" required=true max=100 value=info.name.clone()/>
        <Field label="Bagian" name="section" max=80 value=info.section.clone()/>
        <Field label="Mata pelajaran" name="subject" max=80 value=info.subject.clone()/>
        <Field label="Ruang" name="room" max=80 value=info.room.clone()/>
    }
}
pub fn theme_picker(current: usize) -> impl IntoView {
    view! {
        <fieldset class="theme-picker">
            <legend>"Warna tema"</legend>
            <div>
                {THEME_NAMES.into_iter().enumerate().map(|(i,name)|view!{
                    <label title=name style=format!("--theme:{}",COLORS[i])>
                        <input type="radio" name="theme" class="sr" value=i checked=i==current aria-label=name/>
                        <span>{icon("check",20)}</span>
                    </label>
                }).collect_view()}
            </div>
        </fieldset>
    }
}
pub fn read_settings(f: &Fields, info: &mut Settings) {
    info.theme = f.text("theme").parse().ok();
    info.name = f.text("name");
    info.subject = f.text("subject");
    info.room = f.text("room");
    info.section = f.text("section");
}

/// Open an existing desktop side panel as a sheet on compact screens. Keeping
/// the same controls in the DOM preserves form and autosave state on resize.
pub fn panel_button(id: &'static str, symbol: &'static str, title: String) -> AnyView {
    view!{
        <button class="btn outline" type="button" aria-haspopup="dialog" aria-controls=id data-panel-open=id>
            {icon(symbol,18)}<span class="cut">{title}</span>
        </button>
    }.into_any()
}

pub fn panel_heading(label: &'static str) -> AnyView {
    view!{
        <div class="panel-heading">
            <strong>{label}</strong>
            <button type="button" class="ib" aria-label="Tutup panel" data-panel-close="true">{icon("close",22)}</button>
        </div>
    }.into_any()
}
