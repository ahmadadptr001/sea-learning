use crate::{components::*, model::*};
use leptos::prelude::*;

/// Only use people and shared classes in the viewer's authenticated projection.
/// A profile URL never performs a global account lookup.
pub fn profile(w: &Workspace, id: Id) -> AnyView {
    let person = w.person(id);
    if id <= 0 || person.id != id {
        return view! {
            <div class="inner profile-missing">
                {empty("Profil tidak tersedia", "Anda hanya dapat melihat profil anggota yang berbagi kelas dengan Anda.")}
                <a class="btn outline" href="/dashboard">"Kembali ke Beranda"</a>
            </div>
        }.into_any();
    }
    let own = id == w.me.id;
    let role = if person.teacher() { "Guru" } else { "Siswa" };
    let can_grade = w.me.teacher() && !person.teacher();
    let contact = (own || can_grade) && !person.login.is_empty();
    let classes = w
        .classes
        .iter()
        .filter(|c| c.people.iter().any(|p| p.id == id))
        .collect::<Vec<_>>();
    let count = classes.len();
    let color = classes.first().map_or(COLORS[0], |c| c.color());
    let name = person.name.clone();
    let rows = classes.into_iter().map(|c| {
        let position = if !person.teacher() {"Siswa"} else if c.owner==id {"Pemilik kelas"} else {"Guru pendamping"};
        let title=c.title(false);
        let detail = [position, c.info.semester.as_str(), if c.archived {"Diarsipkan"} else {""}]
            .into_iter().filter(|s|!s.is_empty()).collect::<Vec<_>>().join(" · ");
        view!{
            <li class="profile-course">
                <a class="row grow" href=c.href("")>
                    <span class="class-avatar" style:background-color=c.color()>{c.info.name.chars().next().unwrap_or('?').to_uppercase().to_string()}</span>
                    <span class="grow"><strong>{title.clone()}</strong><small>{detail}</small></span>
                    {(!can_grade).then(||icon("right",20))}
                </a>
                {can_grade.then(||view!{
                    <a class="btn text" href=c.href(&format!("nilai/{id}")) aria-label=format!("Lihat nilai di {title}")>"Lihat nilai"{icon("right",18)}</a>
                })}
            </li>
        }
    }).collect_view();
    view!{
        <div class="inner member-profile">
            <a class="profile-back" href="/dashboard">{icon("left",18)}"Beranda"</a>
            <section class="box profile-identity" style=format!("--accent:{color}")>
                {avatar(&person,92)}
                <div class="grow">
                    {chip(role,if person.teacher(){"info"}else{"success"})}
                    <h1>{name}</h1>
                    {(person.display()!=person.name).then(||view!{<p class="muted">{person.display().to_owned()}</p>})}
                    {contact.then(||view!{<p class="muted">{person.login.clone()}</p>})}
                </div>
                {own.then(||view!{<a class="btn outline" href="/dashboard/pengaturan">{icon("edit",18)}"Edit profil"</a>})}
            </section>
            <section class="box profile-courses">
                <h2>{if own {"Kelas saya"}else{"Kelas bersama"}}<span>{count}</span></h2>
                {if count==0 {
                    view!{<p class="muted">"Belum ada kelas."</p>}.into_any()
                }else{view!{<ul>{rows}</ul>}.into_any()}}
            </section>
        </div>
    }.into_any()
}
