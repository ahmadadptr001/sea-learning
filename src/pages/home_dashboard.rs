use crate::{api, components::*, model::*};
use chrono::{Datelike, Timelike};
use leptos::{prelude::*, task::spawn_local};

pub fn home(ui: Ui, w: &Workspace) -> AnyView {
    let teacher = w.me.teacher();
    let today = local(w.now, w.prefs.zone);
    let greeting = match today.hour() {
        4..=10 => "pagi",
        11..=14 => "siang",
        15..=18 => "sore",
        _ => "malam",
    };
    let day = format!(
        "{}, {} {}",
        DAYS[today.weekday().num_days_from_monday() as usize],
        today.day(),
        MONTHS[today.month0() as usize]
    );
    let pending = review_rows(w, 3);
    let has_classes = w.active().next().is_some();
    view!{
        <div class="pad">
            <div class="page-title spread">
                <div><h1>{format!("Selamat {greeting}, {}",w.me.display())}</h1><p class="muted">{day}</p></div>
                <button class="btn primary" on:click=move |_|open("join-create")>{icon("plus",18)}{if teacher {"Buat kelas"}else{"Gabung kelas"}}</button>
            </div>
            {if has_classes {
                view!{
                    <div class="home-grid">
                        <div class="class-grid">{w.active().map(|c|card(ui,w,c)).collect_view()}</div>
                        <aside class="stack" aria-label="Ringkasan dan agenda">
                            <section class="box dashboard-box">
                                <h2><a href=if teacher {"/dashboard/perlu-dinilai"}else{"/dashboard/tugas"}>{if teacher {"Perlu dinilai"}else{"Tugas saya"}}</a></h2>
                                {pending}
                            </section>
                            {super::calendar::this_week(ui,w)}
                        </aside>
                    </div>
                }.into_any()
            } else {
                empty(if teacher {"Buat kelas pertama Anda"}else{"Gabung ke kelas pertama Anda"},
                    if teacher {"Bagikan tautan atau kode kelas kepada siswa setelah membuat kelas."}else{"Buka tautan dari guru, atau pilih Gabung kelas dan masukkan kode."}).into_any()
            }}
        </div>
    }.into_any()
}

fn card(ui: Ui, w: &Workspace, c: &Class) -> AnyView {
    let next = c
        .grades()
        .filter(|t| t.due >= w.now && (w.me.teacher() || !t.work(w.me.id).handed_in()))
        .min_by_key(|t| t.due);
    view!{
        <article class="class-card">
            <a class="card-head" href=c.href("") style:background-color=c.color() aria-label=format!("Buka kelas {} {}",c.info.name,c.section())>
                <h2>{c.info.name.clone()}</h2>" "<p>{c.section()}</p>
            </a>
            {class_menu(ui,w,c,true)}
            <div class="class-next">
                <small>"Tugas berikutnya"</small>
                {if let Some(t)=next {
                    view!{<div><strong class="cut" title=t.title.clone()>{t.title.clone()}</strong><span class="muted">{format!("Tenggat {}",w.label_date(t.due))}</span></div>}.into_any()
                }else{view!{<p>"Belum ada tugas mendatang"</p>}.into_any()}}
            </div>
            <div class="card-actions">
                {share_button(ui,c,true)}
                {icon_link("task",&format!("Tugas {}",c.title(false)),c.href("tugas"))}
                {icon_link("folder",&format!("Materi {}",c.title(false)),c.href("materi"))}
            </div>
        </article>
    }.into_any()
}

fn review_rows(w: &Workspace, limit: usize) -> AnyView {
    let mut rows = w
        .tasks()
        .filter_map(|(c, t)| {
            let n = if w.me.teacher() {
                t.stats().pending()
            } else {
                usize::from(!t.work(w.me.id).handed_in())
            };
            (n > 0).then_some((c, t, n))
        })
        .collect::<Vec<_>>();
    if rows.is_empty() {
        return view! {<p class="muted">"Semua pekerjaan sudah selesai."</p>}.into_any();
    }
    if w.me.teacher() {
        rows.sort_by_key(|(_, _, n)| std::cmp::Reverse(*n));
    } else {
        rows.sort_by_key(|(_, t, _)| if t.due == 0 { i64::MAX } else { t.due });
    }
    rows.into_iter().take(limit).map(|(c,t,n)|view!{
        <a class="mini-row" href=w.task_href(c,t)>
            {circle("task",c.color())}
            <span class="grow"><strong class="cut" title=t.title.clone()>{t.title.clone()}</strong>
                <small>{if w.me.teacher() && limit==3 && !c.info.section.is_empty(){c.info.section.clone()}else{c.title(false)}}</small></span>
            {if w.me.teacher(){chip(n.to_string(),"info")}else{chip(if t.due==0{"Tanpa tenggat".into()}else{w.label_date(t.due)},if t.overdue(w.now){"error"}else{"info"})}}
        </a>
    }).collect_view().into_any()
}

pub fn review(w: &Workspace) -> AnyView {
    view!{<div class="pad">
        <div class="page-title"><h1>"Perlu dinilai"</h1><p class="muted">{format!("{} pekerjaan dari semua kelas",w.pending())}</p></div>
        {review_rows(w,usize::MAX)}
    </div>}.into_any()
}

pub fn archives(ui: Ui, w: &Workspace) -> AnyView {
    let archived = w.classes.iter().filter(|c| c.archived).collect::<Vec<_>>();
    view!{<div class="pad">
        <h1>"Kelas diarsipkan"</h1>
        <div class="banner-info">{icon("archive",21)}{if w.me.teacher() {"Kelas yang diarsipkan bersifat baca saja. Pulihkan untuk mengaktifkannya kembali."}else{"Kelas yang diarsipkan bersifat baca saja."}}</div>
        {archived.is_empty().then(||empty("Belum ada kelas yang diarsipkan.","Kelas lama Anda akan muncul di sini."))}
        <div class="archive-grid">
            {archived.into_iter().map(|c|{
                let id=c.id;
                view!{
                    <article class="class-card">
                        <a href=c.href("") class="card-head"><h2>{c.info.name.clone()}</h2>" "<p>{format!("{} · {}",c.section(),c.info.semester)}</p></a>
                        <div class="card-actions">
                            {leave_button(ui,w,c)}
                            {if c.owner==w.me.id {view!{<button class="btn text" on:click=move |_|ui.apply(id,Edit::Archive(false),None,Some(Undo::Restore(id)))>"Pulihkan"</button>}.into_any()}
                            else {view!{<a class="btn text" href=c.href("")>"Buka kelas"</a>}.into_any()}}
                        </div>
                    </article>
                }
            }).collect_view()}
        </div>
    </div>}.into_any()
}

pub fn invite(ui: Ui, token: &str) -> AnyView {
    let token = token.to_string();
    view! {<div class="empty">
        <span>{icon("user",36)}</span><h1>"Undangan kelas"</h1>
        <p>"Terima undangan dengan akun yang diundang oleh guru."</p>
        <div class="actions"><a class="btn text" href="/dashboard">"Batal"</a>
        <button class="btn primary" disabled=move ||ui.busy.get() on:click=move |_|{
            let token=token.clone();
            ui.busy.set(true);
            spawn_local(async move{
                let result=api::change(Command::Accept{token}).await;
                let href=result.as_ref().ok().map(|r|format!("/dashboard/kelas/{}",r.id));
                ui.finish(result,href,None).await;
            });
        }>"Terima undangan"</button></div>
    </div>}
    .into_any()
}
