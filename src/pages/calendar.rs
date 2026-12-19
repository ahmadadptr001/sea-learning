use crate::{
    components::*,
    model::{MONTHS as BULAN, SHORT as BULAN_PENDEK, *},
};
use chrono::{Datelike, Days, Months, NaiveDate};
use leptos::{ev, prelude::*};

mod movement;

const NAMA_HARI: [&str; 7] = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];

#[derive(Clone, Copy, PartialEq)]
enum Tampilan {
    Bulan,
    Minggu,
    Agenda,
}

const TAMPILAN: [(Tampilan, &str); 3] = [
    (Tampilan::Bulan, "Bulan"),
    (Tampilan::Minggu, "Minggu"),
    (Tampilan::Agenda, "Agenda"),
];

/// Semua tanggal yang tampil di grid bulan (Senin sampai Minggu), termasuk
/// sisa hari dari bulan sebelum dan sesudahnya.
fn kisi_bulan(fokus: NaiveDate) -> Vec<NaiveDate> {
    let awal = fokus.with_day(1).unwrap_or(fokus);
    let geser = awal.weekday().num_days_from_monday() as u64;
    let mulai = awal - Days::new(geser);
    let hari_bulan =
        (awal.checked_add_months(Months::new(1)).unwrap_or(awal) - awal).num_days() as u64;
    let jumlah_minggu = (geser + hari_bulan).div_ceil(7);

    (0..jumlah_minggu * 7)
        .map(|i| mulai + Days::new(i))
        .collect()
}

/// Tujuh hari (Senin sampai Minggu) dari minggu yang memuat `fokus`.
fn minggu_dari(fokus: NaiveDate) -> Vec<NaiveDate> {
    let mulai = fokus - Days::new(fokus.weekday().num_days_from_monday() as u64);
    (0..7).map(|i| mulai + Days::new(i)).collect()
}

/// Pindah satu periode: satu minggu atau satu bulan.
fn geser(tanggal: NaiveDate, tampilan: Tampilan, arah: i32) -> NaiveDate {
    let maju = arah > 0;
    match tampilan {
        Tampilan::Minggu => {
            if maju {
                tanggal + Days::new(7)
            } else {
                tanggal - Days::new(7)
            }
        }
        _ => {
            let hasil = if maju {
                tanggal.checked_add_months(Months::new(1))
            } else {
                tanggal.checked_sub_months(Months::new(1))
            };
            hasil.unwrap_or(tanggal)
        }
    }
}

fn judul_periode(tampilan: Tampilan, fokus: NaiveDate) -> String {
    match tampilan {
        Tampilan::Minggu => {
            let hari = minggu_dari(fokus);
            let (a, b) = (hari[0], hari[6]);
            format!(
                "{} {} – {} {} {}",
                a.day(),
                BULAN_PENDEK[a.month0() as usize],
                b.day(),
                BULAN_PENDEK[b.month0() as usize],
                b.year(),
            )
        }
        _ => format!("{} {}", BULAN[fokus.month0() as usize], fokus.year()),
    }
}

#[derive(Clone, Default)]
struct Acara {
    id: Id,
    source: AgendaItem,
    owner: bool,
    order: Vec<u8>,
    kelas: Id,
    nama: String,
    kelas_nama: String,
    bagian: String,
    judul: String,
    tujuan: String,
    waktu: Timestamp,
    warna: &'static str,
    jenis: &'static str,
    pengajar: Person,
    aksi: &'static str,
    selesai: bool,
    nilai: Option<(u32, u32)>,
}

#[derive(Clone, Copy)]
struct Planner {
    ui: Ui,
    picked: RwSignal<Acara>,
    date: RwSignal<NaiveDate>,
    focus: RwSignal<NaiveDate>,
    mode: RwSignal<usize>,
    filter: Id,
    editable: bool,
    zone: i32,
}
impl Planner {
    fn remember(self) {
        self.ui.calendar.set(Some((
            self.focus.get_untracked(),
            self.mode.get_untracked(),
        )));
    }
    fn add(self, day: NaiveDate) {
        if !self.editable {
            return;
        }
        if let Some(form) = document().get_element_by_id("set-event") {
            use leptos::wasm_bindgen::JsCast;
            form.unchecked_into::<web_sys::HtmlFormElement>().reset();
        }
        self.date.set(day);
        open("plan");
    }
    fn show(self, item: &Acara) {
        self.picked.set(item.clone());
        open("appointment");
    }
    fn folder(self, entries: &[&Acara], date: &str) -> AnyView {
        let count = entries.len();
        let cards = entries.iter().copied().map(|item| {
            let symbol = match item.jenis {
                "Tenggat tugas" => "task",
                "Penerbitan materi" => "page",
                "Khusus guru" => "user",
                _ => "calendar",
            };
            let time = time(item.waktu, self.zone);
            let body = view! {
                {item.owner.then(||view!{<span class="agenda-grab" aria-hidden="true">{icon("grip",18)}</span>})}
                <span class="sheet-heading">
                    <strong>{item.kelas_nama.clone()}</strong>
                    {(!item.bagian.is_empty()).then(||view!{<small>{item.bagian.clone()}</small>})}
                </span>
                <span class="sheet-row sheet-title">
                    {icon(symbol,20)}<span>{item.judul.clone()}</span>
                    {item.selesai.then(||view!{<span class="sheet-tick">{icon("check",20)}<span class="sr">"Tugas dikumpulkan"</span></span>})}
                </span>
                <span class="sheet-row sheet-time">{icon("clock",18)}<span>{time}</span>
                    {item.selesai.then(||view!{<span class="sheet-sent" aria-hidden="true">"Dikumpulkan"</span>})}
                </span>
                {item.nilai.map(|(score, points)|view!{
                    <span class="sheet-row sheet-grade">
                        {icon("medal",20)}"Nilai"<b>{score}<small>{format!("/{points}")}</small></b>
                    </span>
                })}
            };
            let action = if self.editable && !item.tujuan.is_empty() {
                view!{<a class="calendar-event agenda-sheet" href=item.tujuan.clone() draggable="false"
                    aria-describedby=item.owner.then_some("move-agenda-help") aria-keyshortcuts=item.owner.then_some(movement::SHORTCUTS)>{body}</a>}.into_any()
            } else {
                let data = item.clone();
                view!{<button type="button" class="calendar-event agenda-sheet" aria-haspopup="dialog"
                    aria-describedby=item.owner.then_some("move-agenda-help") aria-keyshortcuts=item.owner.then_some(movement::SHORTCUTS)
                    on:click=move |_|self.show(&data)>{body}</button>}.into_any()
            };
            view!{<div class="stack-card" class:movable=item.owner data-card-key=item.drag_key() data-paper=item.paper()>{action}</div>}
        }).collect_view();
        view!{
            <sea-agenda class="event-stack" class:solo=(count==1) role="group" aria-label=date.to_owned()>
                <span class="folder-back" aria-hidden="true"></span>
                <span class="folder-leaves" aria-hidden="true"></span>
                <button type="button" class="folder-grip" aria-expanded="false"
                    aria-label=format!("{count} agenda, {date}")>
                    {(count>1).then(||view!{<span>{format!("{count} agenda")}{icon("up",14)}</span>})}
                </button>
                <div class="agenda-sheets">
                    {cards}
                    {(count>3).then(||view!{
                        <div class="fan-controls" hidden>
                            <button type="button" aria-label="Agenda sebelumnya">{icon("left",20)}</button>
                            <span aria-live="polite"></span>
                            <button type="button" aria-label="Agenda berikutnya">{icon("right",20)}</button>
                        </div>
                    })}
                </div>
                <span class="folder-pocket" aria-hidden="true"></span>
            </sea-agenda>
        }.into_any()
    }
    fn entry(self, item: &Acara) -> AnyView {
        let title = format!(
            "{} · {} · {}",
            item.judul,
            item.nama,
            time(item.waktu, self.zone)
        );
        let when = time(item.waktu, self.zone);
        let symbol = match item.jenis {
            "Tenggat tugas" => "task",
            "Penerbitan materi" => "folder",
            "Khusus guru" => "user",
            _ => "calendar",
        };
        let tone = item.warna;
        let card = || {
            view! {
                {item.owner.then(||view!{<span class="agenda-grab" aria-hidden="true">{icon("grip",18)}</span>})}
                    <span class=format!("agenda-icon {tone}") aria-hidden="true">{icon(symbol,18)}</span>
                <span class="agenda-main">
                    <strong class="agenda-title">{item.judul.clone()}</strong>
                    <small class="agenda-meta">{format!("{} · {}", item.nama, when)}</small>
                </span>
                {item.selesai.then(||view!{<span class="chip success agenda-state">"Selesai"</span>})}
                {(!item.tujuan.is_empty()).then(||view!{
                    <span class="agenda-go" aria-hidden="true">{icon("right",16)}</span>
                })}
            }
        };
        if !self.editable || item.tujuan.is_empty() {
            let data = item.clone();
            view!{<button type="button" aria-haspopup="dialog" class="calendar-event agenda-entry" class:movable=item.owner
                data-card-key=item.drag_key() data-paper=item.paper() draggable="false" aria-describedby=item.owner.then_some("move-agenda-help")
                aria-keyshortcuts=item.owner.then_some(movement::SHORTCUTS) title=title on:click=move |_|self.show(&data)>{card()}</button>}.into_any()
        } else {
            view!{<a class="calendar-event agenda-entry" class:movable=item.owner
                data-card-key=item.drag_key() data-paper=item.paper() draggable="false" aria-describedby=item.owner.then_some("move-agenda-help")
                aria-keyshortcuts=item.owner.then_some(movement::SHORTCUTS) title=title href=item.tujuan.clone()>{card()}</a>}.into_any()
        }
    }
}

impl Acara {
    fn key(&self) -> String {
        format!(
            "{}/{}/{}/{}/{}",
            self.kelas, self.id, self.tujuan, self.waktu, self.judul
        )
    }
}

pub(crate) fn dismiss_missing_agenda(w: &Workspace) {
    let Ok(Some(element)) = document().query_selector("#appointment[open] [data-agenda]") else {
        return;
    };
    if let Some(key) = element.get_attribute("data-agenda") {
        if !events(w, 0).iter().any(|e| e.key() == key) {
            if let Some(d) = dialog("appointment") {
                d.close();
            }
        }
    }
}

fn events(w: &Workspace, filter: Id) -> Vec<Acara> {
    let mut items = Vec::new();
    for c in w.active().filter(|c| filter == 0 || filter == c.id) {
        let pengajar = |author| w.person(if author == 0 { c.owner } else { author });
        let base = Acara {
            kelas: c.id,
            owner: w.me.teacher() && c.owner == w.me.id,
            nama: c.title(false),
            kelas_nama: c.info.name.clone(),
            bagian: c.info.section.clone(),
            warna: [
                "info",
                "success",
                "warn",
                "teal-bg",
                "error",
                "violet-bg",
                "indigo-bg",
                "pink-bg",
            ][c.color % COLORS.len()],
            ..Default::default()
        };
        for t in c.grades().filter(|t| t.due != 0) {
            let work = (!w.me.teacher()).then(|| t.work(w.me.id));
            items.push(Acara {
                source: AgendaItem::Task(t.id),
                order: t.calendar_order.clone(),
                judul: t.title.clone(),
                tujuan: w.task_href(c, t),
                waktu: t.due,
                jenis: "Tenggat tugas",
                pengajar: pengajar(t.author),
                aksi: "Buka tugas",
                selesai: work.as_ref().is_some_and(|v| v.handed_in()),
                nilai: work.and_then(|v| v.returned_score()).map(|n| (n, t.points)),
                ..base.clone()
            });
        }
        for m in &c.materials {
            let Some(at) = m.agenda_time() else { continue };
            items.push(Acara {
                source: AgendaItem::Material(m.id),
                order: m.calendar_order.clone(),
                judul: m.title.clone(),
                tujuan: c.href(&format!("materi/{}", m.id)),
                waktu: at,
                jenis: "Penerbitan materi",
                pengajar: pengajar(m.author),
                aksi: "Buka materi",
                ..base.clone()
            });
        }
        for e in &c.events {
            items.push(Acara {
                id: e.id,
                source: AgendaItem::Event(e.id),
                order: e.calendar_order.clone(),
                judul: e.title.clone(),
                waktu: e.at,
                pengajar: pengajar(e.author),
                jenis: if e.teachers_only {
                    "Khusus guru"
                } else {
                    "Kegiatan kelas"
                },
                warna: if e.teachers_only {
                    "neutral"
                } else {
                    base.warna
                },
                ..base.clone()
            });
        }
    }
    items.sort_by_key(|e| e.waktu);
    items
}

pub fn calendar(ui: Ui, w: &Workspace, filter: Option<Id>) -> AnyView {
    if filter.is_some_and(|id| w.class(id).is_none_or(|c| c.archived)) {
        return view!{
            <div class="inner calendar">
                <h1>"Kalender"</h1>
                {empty("Kalender kelas tidak tersedia","Ikuti kelas aktif untuk melihat agendanya.")}
                <a class="btn outline" href="/dashboard/kalender">"Semua kelas"</a>
            </div>
        }.into_any();
    }
    let filter = filter.unwrap_or(0);
    let zone = w.prefs.zone;
    let today = local(w.now, zone).date();
    let (first, mode) = ui.calendar.get_untracked().unwrap_or((today, 0));
    let p = Planner {
        ui,
        picked: RwSignal::new(Acara::default()),
        date: RwSignal::new(today),
        focus: RwSignal::new(first),
        mode: RwSignal::new(mode),
        filter,
        editable: w.me.teacher() && w.active().next().is_some(),
        zone,
    };
    let mut entries = events(w, filter);
    entries.sort_by_cached_key(|e| (local(e.waktu, zone).date(), e.position()));
    let movable = entries.iter().any(|e| e.owner);
    let data = StoredValue::new(entries);
    let shift = move |dir| {
        p.focus
            .update(|date| *date = geser(*date, TAMPILAN[p.mode.get_untracked()].0, dir));
        p.remember();
    };
    let content = move || {
        let mode = TAMPILAN[p.mode.get()].0;
        let focus = p.focus.get();
        let week = mode == Tampilan::Minggu;
        let days = if week {
            minggu_dari(focus)
        } else {
            kisi_bulan(focus)
        };
        if mode == Tampilan::Agenda {
            return data.with_value(|items| agenda(p, focus, items));
        }
        let rows=data.with_value(|items|days.into_iter().map(|date|{
            let events=items.iter().filter(|e|local(e.waktu,zone).date()==date).collect::<Vec<_>>();
            let n=events.len();
            let label=format!("{} {} {}",date.day(),MONTHS[date.month0() as usize],date.year());
            let entries = if n > 0 {
                p.folder(&events, &label)
            } else {
                ().into_any()
            };
            let number=if p.editable{
                view!{
                    <button class="calendar-day" aria-label=format!("Buat kegiatan {label}") title="Buat kegiatan" on:click=move |_|p.add(date)>
                        <span>{date.day()}</span>
                    </button>
                }.into_any()
            }else{view!{<div class="calendar-day" aria-label=label><span>{date.day()}</span></div>}.into_any()};
            view!{
                <div class="date-cell" data-day=date.to_string() class:other={!week && date.month()!=focus.month()} class:today=date==today aria-current=(date==today).then_some("date")>
                    {number}
                    {entries}
                </div>
            }
        }).collect_view());
        view!{
            <div class="calendar-scroll" role="region" aria-label="Kalender kelas" tabindex="0">
                <div class="dates" class:week=week>
                    {NAMA_HARI.into_iter().map(|label|view!{<div class="weekday">{label}</div>}).collect_view()}
                    {rows}
                </div>
            </div>
        }.into_any()
    };
    let modal = event_forms(w, p);
    view!{
        <div class="inner calendar">
            <header class="spread">
                <h1>{move ||judul_periode(TAMPILAN[p.mode.get()].0,p.focus.get())}</h1>
                <div class="actions">
                    <div class="row">
                        {icon_button("left","Periode sebelumnya",move ||shift(-1))}
                        {icon_button("right","Periode berikutnya",move ||shift(1))}
                        <button class="btn outline" on:click=move |_|{p.focus.set(today);p.remember();}>"Hari ini"</button>
                    </div>
                    <div class="row">
                        {TAMPILAN.into_iter().enumerate().map(|(i,(_,name))|view!{
                            <button class="btn" class:tonal=move ||p.mode.get()==i class:outline=move ||p.mode.get()!=i
                                aria-pressed=move ||(p.mode.get()==i).to_string() on:click=move |_|{p.mode.set(i);p.remember();}>{name}</button>
                        }).collect_view()}
                    </div>
                </div>
            </header>
            {w.class(filter).map(|c|view!{
                <div class="banner-info spread"><a class="link" href=c.href("")>{c.title(false)}</a><a class="link" href="/dashboard/kalender">"Semua kelas"</a></div>
            })}
            {movable.then(||view!{
                <span id="move-agenda-help" class="sr">"Seret kartu ke tanggal lain atau ke posisi kartu lain. Tekan Alt dan panah kiri atau kanan untuk pindah hari, atas atau bawah untuk mengurutkan."</span>
                <input type="hidden" class="move-agenda" on:change=move |ev|data.with_value(|items|p.move_card(items,event_target_value(&ev)))/>
            })}
            {content}
            {modal}
        </div>
    }.into_any()
}

fn agenda(p: Planner, focus: NaiveDate, items: &[Acara]) -> AnyView {
    let days = kisi_bulan(focus);
    let mut visible = 0;
    let rows = days
        .iter()
        .filter(|d| d.month() == focus.month())
        .filter_map(|day| {
            let entries = items
                .iter()
                .filter(|e| local(e.waktu, p.zone).date() == *day)
                .collect::<Vec<_>>();
            if entries.is_empty() {
                return None;
            }
            visible += entries.len();
            let label = format!(
                "{}, {} {}",
                DAYS[day.weekday().num_days_from_monday() as usize],
                day.day(),
                MONTHS[day.month0() as usize]
            );
            Some(view! {
                <section data-day=day.to_string()>
                    <h2>{label}</h2>
                    {entries.into_iter().map(|e|p.entry(e)).collect_view()}
                </section>
            })
        })
        .collect_view();
    view!{
        <div class="agenda-list">
            {(visible==0).then(||empty("Tidak ada agenda","Belum ada kegiatan atau tenggat pada bulan ini."))}
            {rows}
            {p.editable.then(||view!{<button class="btn outline" on:click=move |_|p.add(focus)>{icon("plus",18)}"Buat kegiatan"</button>})}
        </div>
    }.into_any()
}

fn event_forms(w: &Workspace, p: Planner) -> AnyView {
    let Planner { ui, zone, .. } = p;
    let choices = w
        .active()
        .map(|c| view! {<option value=c.id selected=p.filter==c.id>{c.title(false)}</option>})
        .collect_view();
    let add = move |e: ev::SubmitEvent| {
        let f = Fields::submit(&e);
        let at = timestamp(&format!("{}T{}", f.text("day"), f.text("time")), zone);
        let class = f.id("class");
        let title = f.text("title");
        let teachers_only = f.on("private");
        p.remember();
        ui.edit(
            class,
            Edit::Event {
                title,
                at,
                teachers_only,
            },
        );
    };
    view!{
        {p.editable.then(||view!{
            <Modal id="plan" title="Buat kegiatan">
                <form id="set-event" on:submit=add>
                    <div class="stack">
                        <Field name="title" label="Nama kegiatan *" required=true max=140/>
                        <label class="field"><span>"Kelas"</span><select name="class" required>{choices}</select></label>
                        <label class="field"><span>"Tanggal"</span>
                            <input type="date" required name="day" prop:value=move ||p.date.get().to_string()
                                on:input=move |e|{
                                    if let Ok(day)=event_target_value(&e).parse::<NaiveDate>(){p.date.set(day);}
                                }/>
                        </label>
                        <Field name="time" kind="time" label="Jam" required=true value="09:00"/>
                        {switch("Khusus guru","Sembunyikan kegiatan ini dari siswa","private",false)}
                    </div>
                    {actions("Simpan kegiatan",false)}
                </form>
            </Modal>
        })}
        {details(p.ui,p.picked,zone,p.editable)}
    }.into_any()
}

fn details(ui: Ui, picked: RwSignal<Acara>, zone: i32, editable: bool) -> AnyView {
    let remove = move |_| {
        let e = picked.get_untracked();
        close();
        ui.confirm(
            "Hapus kegiatan?",
            format!("“{}” akan dihapus dari kalender kelas.", e.judul),
            "Hapus",
            true,
            move || ui.edit(e.kelas, Edit::DeleteEvent { id: e.id }),
        );
    };
    let when = move || {
        let d = local(picked.with(|e| e.waktu), zone);
        let region = match zone {
            7 => "WIB",
            9 => "WIT",
            _ => "WITA",
        };
        format!(
            "{}, {} {} {} · {} {region}",
            DAYS[d.weekday().num_days_from_monday() as usize],
            d.day(),
            MONTHS[d.month0() as usize],
            d.year(),
            d.format("%H.%M")
        )
    };
    view!{
        <Modal id="appointment" title="Detail agenda">
            {move ||picked.with(|e|chip(e.jenis,e.warna))}
            <h3>{move ||picked.with(|e|e.judul.clone())}</h3>
            <dl class="agenda-facts" data-agenda=move ||picked.with(Acara::key)>
                <div>
                    <dt>{icon("calendar",20)}"Waktu"</dt>
                    <dd>{when}</dd>
                </div>
                <div>
                    <dt>{icon("folder",20)}"Kelas penyelenggara"</dt>
                    <dd><a class="link" on:click=move |_|close() href=move ||picked.with(|e|format!("/dashboard/kelas/{}",e.kelas))>
                        {move ||picked.with(|e|e.nama.clone())}
                    </a></dd>
                </div>
                <div>
                    <dt>{icon("user",20)}"Guru"</dt>
                    <dd>{move ||picked.with(|e|profile_name(&e.pengajar))}</dd>
                </div>
            </dl>
            <div class="actions end">
                {editable.then(||view!{
                    <button class="btn text red" hidden=move ||picked.with(|e|e.id==0) on:click=remove>"Hapus kegiatan"</button>
                })}
                <button class=move ||if picked.with(|e|e.tujuan.is_empty()){"btn primary"}else{"btn text"}
                    on:click=move |_|close()>"Tutup"</button>
                {move ||picked.with(|e|(!e.tujuan.is_empty()).then(||view!{
                    <a class="btn primary" href=e.tujuan.clone() on:click=move |_|close()>{e.aksi}{icon("right",18)}</a>
                }))}
            </div>
        </Modal>
    }.into_any()
}

pub(super) fn this_week(ui: Ui, w: &Workspace) -> AnyView {
    let picked = RwSignal::new(Acara::default());
    let upcoming = events(w, 0)
        .into_iter()
        .filter(|e| !e.selesai && (w.now..=w.now + 7 * 86400).contains(&e.waktu))
        .take(3)
        .collect::<Vec<_>>();
    let teacher = w.me.teacher();
    let rows=upcoming.into_iter().map(|item|{
        let d=local(item.waktu,w.prefs.zone);
        let label=view!{
            <span class="date-tile">{d.day()}<small>{SHORT[d.month0() as usize]}</small></span>
            <span class="grow"><strong class="cut" title=item.judul.clone()>{item.judul.clone()}</strong><small>{item.nama.clone()}</small></span>
        };
        if teacher && !item.tujuan.is_empty(){
            view!{<a class="mini-row" href=item.tujuan>{label}</a>}.into_any()
        }else{
            view!{<button type="button" class="mini-row full" aria-haspopup="dialog" data-paper=item.paper()
                on:click=move |_|{picked.set(item.clone());open("appointment");}>{label}</button>}.into_any()
        }
    }).collect::<Vec<_>>();
    view!{
        <section class="box dashboard-box">
            <h2><a href="/dashboard/kalender">"Agenda minggu ini"</a></h2>
            {rows.is_empty().then(||view!{<p class="muted">"Tidak ada agenda dalam tujuh hari ke depan."</p>})}
            {rows}
        </section>
        {details(ui,picked,w.prefs.zone,teacher)}
    }.into_any()
}
