use crate::components::icon;
use leptos::prelude::*;

type Detail = (&'static str, &'static str, &'static str);

fn result(symbol: &'static str, heading: &'static str, details: [Detail; 4]) -> impl IntoView {
    view! {
        <div class="flow-result">
            <div class="flow-caption">
                {icon(symbol, 18)}<strong>{heading}</strong>
                <span class="flow-status">{icon("check", 11)}</span>
            </div>
            <div class="flow-fields">
                {details.into_iter().map(|(symbol,label,value)|view!{
                    <div class="flow-field">
                        <span>{icon(symbol, 17)}</span>
                        <div><small>{label}</small><strong>{value}</strong></div>
                    </div>
                }).collect_view()}
            </div>
        </div>
    }
}

/// Sample documents are local illustrations, separate from the visitor's classes.
#[component]
pub(super) fn ClassFlow() -> impl IntoView {
    let paused = RwSignal::new(false);
    let bars = [22, 46, 29, 48, 32, 57, 50, 72, 35, 60, 78, 71, 98, 76, 92];

    view! {
        <sea-class-flow class="class-flow" class:paused=move ||paused.get()>
            <div class="flow-stage" role="group"
                aria-label="Contoh alur kelas. Guru membagikan materi, siswa mengumpulkan tugas, lalu guru mengembalikan nilai.">
                <div class="flow-feed" aria-hidden="true">
                    <div class="flow-paper">
                        <div class="flow-caption">{icon("book",17)}<strong>"Materi kelas"</strong><small>"01"</small></div>
                        <img class="flow-cover" src="/ekosistem.svg" width="192" height="128" loading="lazy" alt=""/>
                        <div class="flow-topic"><small>"Biologi"</small><strong>"Ekosistem laut"</strong></div>
                        <div class="flow-pair"><span>"Kelas"</span><b>"XI-A"</b></div>
                        <div class="flow-pair"><span>"Pengajar"</span><b>"Bu Ratna"</b></div>
                    </div>
                    <div class="flow-paper flow-letter">
                        <div class="flow-caption">{icon("page",17)}<strong>"Tugas siswa"</strong><small>"02"</small></div>
                        <div class="flow-topic"><small>"Biologi · XI-A"</small><strong>"Laporan praktikum"</strong></div>
                        <div class="flow-pair"><span>"Nama"</span><b>"Rani Wijaya"</b></div>
                        <div class="flow-pair"><span>"Berkas"</span><b>"Laporan.pdf"</b></div>
                        <div class="flow-pair"><span>"Dikirim"</span><b>"12 Jun, 09.24"</b></div>
                        <div class="flow-sign">
                            <svg viewBox="0 0 76 34" fill="none" stroke="currentColor" stroke-width="1.7"
                                stroke-linecap="round" stroke-linejoin="round">
                                <path d="M3 24C19 18 36 -6 24 5C16 10 4 28 16 24C29 20 37 9 35 15Q32 23 43 15C49 12 39 25 53 18L61 15Q53 20 70 15M12 30L62 20"/>
                            </svg>
                            <i></i>
                        </div>
                    </div>
                    <div class="flow-paper flow-grades">
                        <div class="flow-caption">{icon("medal",17)}<strong>"Penilaian"</strong><small>"03"</small></div>
                        <div class="flow-topic"><small>"Laporan praktikum"</small><strong>"92 "<span>"/ 100"</span></strong></div>
                        <div class="flow-chart">
                            {bars.into_iter().map(|n|view!{<i style:height=format!("{n}%")></i>}).collect_view()}
                        </div>
                        <div class="flow-pair"><span>"Pemahaman"</span><b>"38 / 40"</b></div>
                        <div class="flow-pair"><span>"Analisis"</span><b>"32 / 35"</b></div>
                        <div class="flow-pair"><span>"Penyajian"</span><b>"22 / 25"</b></div>
                    </div>
                </div>
                <canvas class="flow-particles" aria-hidden="true"></canvas>
                <button type="button" class="flow-axis" aria-label="Tampilkan contoh kelas berikutnya"
                    title="Tampilkan contoh kelas berikutnya">
                    <span><img src="/icon.png?v=2" alt="" width="32" height="32"/></span>
                </button>
                <div class="flow-output" aria-live="off">
                    {result("book","Materi dibagikan",[
                        ("page","Materi","Ekosistem laut"),
                        ("book","Kelas","Biologi · XI-A"),
                        ("user","Pengajar","Bu Ratna"),
                        ("send","Penerima","32 siswa"),
                    ])}
                    {result("task","Tugas diterima",[
                        ("user","Siswa","Rani Wijaya"),
                        ("file","Lampiran","Laporan.pdf"),
                        ("clock","Dikirim","12 Jun, 09.24"),
                        ("check","Status","Tepat waktu"),
                    ])}
                    {result("medal","Nilai dikembalikan",[
                        ("user","Siswa","Rani Wijaya"),
                        ("task","Tugas","Praktikum"),
                        ("medal","Nilai","92 / 100"),
                        ("comment","Umpan balik","Analisis tajam"),
                    ])}
                </div>
            </div>
            <button type="button" class="ib flow-toggle"
                aria-label=move ||if paused.get(){"Lanjutkan animasi kelas"}else{"Jeda animasi kelas"}
                on:click=move |_|paused.update(|v| *v=!*v)>
                {move ||icon(if paused.get(){"play"}else{"pause"},18)}
            </button>
        </sea-class-flow>
    }
}
