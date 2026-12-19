use crate::{components::*, model::*};
use leptos::prelude::*;

pub fn list(ui: Ui, w: &Workspace, c: &Class) -> AnyView {
    let editable = w.me.teacher() && !c.archived;
    let klass = c.id;
    let selected = RwSignal::new(-1_i64);
    let drag = RwSignal::new(None::<Id>);
    let mut topics = c.topics.clone();
    topics.push(Topic {
        id: 0,
        name: "Tanpa topik".into(),
    });
    topics.retain(|p| {
        c.tasks
            .iter()
            .any(|t| t.topic == p.id && (!t.deleted || (w.me.teacher() && c.info.show_deleted)))
    });
    let groups=topics.iter().enumerate().map(|(i,topic)|{
        let id=topic.id;
        let prev=i.checked_sub(1).map(|n|topics[n].id);
        let down=topics.get(i+1).is_some_and(|t|t.id>0);
        let after=topics.get(i+2).map_or(0,|t|t.id);
        let rows=c.tasks.iter().filter(|t|t.topic==id && (!t.deleted || (w.me.teacher() && c.info.show_deleted)))
            .map(|t|task_row(ui,w,c,t)).collect_view();
        view!{
            <section class="task-group" hidden=move ||selected.get()!=-1 && selected.get()!=id
                on:dragover=move |ev|{if drag.get_untracked().is_some(){ev.prevent_default();}}
                on:drop=move |ev|{
                    if let Some(from)=drag.get_untracked(){
                        ev.prevent_default();drag.set(None);
                        if from!=id {ui.edit(klass,Edit::MoveTopic{id:from,before:id});}
                    }
                }>
                <div class="spread group-heading">
                    <h2>{topic.name.clone()}</h2>
                    {(editable && id!=0 && (prev.is_some() || down)).then(||view!{
                        <button class="ib" draggable="true" title="Seret atau tekan tombol panah untuk mengurutkan" aria-label=format!("Pindahkan topik {}",topic.name)
                            on:dragstart=move |e|{
                                drag.set(Some(id));
                                if let Some(data)=e.data_transfer(){let _=data.set_data("text/plain",&id.to_string());}
                            }
                            on:dragend=move |_|drag.set(None)
                            on:keydown=move |e|{
                                let target=match e.key().as_str(){"ArrowUp"=>prev,"ArrowDown" if down=>Some(after),_=>None};
                                if let Some(before)=target{e.prevent_default();ui.edit(klass,Edit::MoveTopic{id,before});}
                            }>{icon("grip",20)}</button>
                    })}
                </div>
                {rows}
            </section>
        }
    }).collect_view();
    view!{
        <div class="inner task-index">
            <h1 class="sr">"Tugas kelas"</h1>
            <div class="spread task-controls">
                <div class="actions">
                    {editable.then(||view!{<a class="btn primary" href=c.href("tugas/buat")>{icon("plus",19)}"Buat"</a>})}
                    <a class="btn outline" href=format!("/dashboard/kalender/{}",c.id)>{icon("calendar",17)}"Kalender"</a>
                </div>
                <label class="pill-select">
                    <select aria-label="Filter topik" on:change=move |e|selected.set(event_target_value(&e).parse().unwrap_or(-1))>
                        <option value="-1">"Semua topik"</option>
                        {topics.iter().map(|p|view!{<option value=p.id>{p.name.clone()}</option>}).collect_view()}
                    </select>
                    {icon("down",18)}
                </label>
            </div>
            {groups}
            {topics.is_empty().then(||empty("Belum ada tugas",if editable{"Buat tugas pertama Anda."}else{"Tugas dari guru akan muncul di sini."}))}
        </div>
    }.into_any()
}

fn task_row(ui: Ui, w: &Workspace, c: &Class, t: &Task) -> AnyView {
    let id = t.id;
    let class = c.id;
    let title = if t.title.is_empty() {
        "Tanpa judul".to_string()
    } else {
        t.title.clone()
    };
    let href = w.task_href(c, t);
    let date = if t.state == Visibility::Scheduled {
        format!(
            "Dijadwalkan {}, {}",
            w.label_date(t.publish_at),
            w.label_time(t.publish_at)
        )
    } else {
        w.deadline(t.due)
    };
    let read_only = t.deleted || (c.archived && !t.live());
    let menu=(w.me.teacher() && !c.archived).then(||{
        let copy=if t.live(){format!("/dashboard/kelas/{class}/tugas/{id}")}else{href.clone()};
        let name=title.clone();
        if t.deleted {
            return view!{<button class="btn text" on:click=move |_|ui.edit(class,Edit::DeleteTask{id,undo:true})>"Pulihkan"</button>}.into_any();
        }
        view!{
            <details class="menu">
                <summary class="ib" aria-label=format!("Opsi tugas {title}")>{icon("more",18)}</summary>
                <div class="popup">
                    <a href=c.href(&format!("tugas/{id}/ubah"))>{icon("edit",18)}"Ubah"</a>
                    <a href=c.href(&format!("tugas/{id}/salin"))>{icon("copy",18)}"Duplikat"</a>
                    <button on:click=move |_|ui.copy(format!("{}{copy}",ui.origin()))>{icon("link",18)}"Salin tautan"</button>
                    <button class="red" on:click=move |_|ui.confirm("Hapus tugas?",format!("“{name}” akan disembunyikan dari kelas dan buku nilai."),"Hapus",true,
                        move ||ui.apply(class,Edit::DeleteTask{id,undo:false},None,Some(Undo::Task(class,id))))>{icon("trash",18)}"Hapus"</button>
                </div>
            </details>
        }.into_any()
    });
    let summary = if w.me.teacher() {
        let stats = t.stats();
        let counts = [
            (stats.submitted(), "Diserahkan"),
            (t.total(c).saturating_sub(stats.submitted()), "Ditugaskan"),
            (stats.graded, "Dinilai"),
        ];
        view!{
            {t.deleted.then(||chip("Dihapus","error"))}
            {(!t.live() && !t.deleted).then(||chip(t.state.label(),t.state.tone()))}
            <div class="task-counts">{counts.into_iter().map(|(n,label)|view!{<div><span>{n}</span><small>{label}</small></div>}).collect_view()}</div>
        }.into_any()
    } else {
        let work = t.work(w.me.id);
        let (label, tone) = work.student_status(t.overdue(w.now));
        view!{{work.returned_score().map(|n|view!{<strong>{format!("{n}/{}",t.points)}</strong>})}{chip(label,tone)}}.into_any()
    };
    view! {
        <div class="task-row" data-paper=format!("task-{id}")>
            <a class="grow" href=(!read_only).then_some(href) aria-disabled=read_only.to_string()>
                {circle("task",COLORS[0])}
                <div class="grow"><strong>{title}</strong><small>{date}</small></div>
                {summary}
            </a>
            {menu}
        </div>
    }
    .into_any()
}
