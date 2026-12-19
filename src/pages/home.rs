use super::login::DemoDialog;
use crate::components::{footer_basic::FooterHomeBasic, icon, open};
use leptos::prelude::*;

mod relay;
mod transform;
use relay::ClassRelay;
use transform::ClassFlow;

const FEATURES: [(&str, &str, &str, &str); 4] = [
    (
        "upload",
        "info",
        "Unggah materi",
        "Susun berkas dalam topik, atur status terbit, dan lihat siapa yang sudah membuka.",
    ),
    (
        "task",
        "success",
        "Kelola tugas",
        "Tetapkan tenggat, lampirkan berkas, dan terima pekerjaan siswa.",
    ),
    (
        "check",
        "warn",
        "Nilai dengan rubrik",
        "Beri nilai konsisten dengan rubrik dan komentar pribadi.",
    ),
    (
        "user",
        "error",
        "Kelas yang terhubung",
        "Aliran pengumuman, kalender, dan buku nilai dalam satu tempat.",
    ),
];
const TEACHER: [&str; 4] = [
    "Unggah dan atur materi per topik",
    "Buat tugas dengan rubrik",
    "Nilai dan kembalikan dengan cepat",
    "Pantau kemajuan seluruh kelas",
];
const STUDENT: [&str; 4] = [
    "Lihat tugas dan tenggat di satu tempat",
    "Serahkan pekerjaan dalam satu ketukan",
    "Baca materi kapan saja",
    "Pantau nilai dan umpan balik",
];

#[component]
pub fn HomePage() -> impl IntoView {
    let laser_paused = RwSignal::new(false);
    let session = expect_context::<crate::layouts::public_layout::PublicSession>();
    view! {
        <div class="landing">
            <section class="hero" aria-labelledby="hero-title">
                <h1 id="hero-title">"Kelas yang rapi, dari materi hingga nilai."</h1>
                <div class="pitch">
                    <p>"Unggah materi, bagikan tugas, dan beri umpan balik dalam satu tempat yang cepat dan mudah dipakai."</p>
                    <div class="actions">
                        <Suspense>
                            {move ||if session.active() {
                                view!{
                                    <a class="btn primary large" href="/dashboard">"Buka kelas saya"</a>
                                    <a class="btn outline large" href="/dashboard/kalender">{icon("calendar",20)}"Kalender"</a>
                                }.into_any()
                            }else{
                                view!{
                                    <a class="btn primary large" href="/masuk">"Mulai sekarang"</a>
                                    <button class="btn outline large" on:click=move |_|open("demo")>"Lihat demo"</button>
                                }.into_any()
                            }}
                        </Suspense>
                    </div>
                </div>
                <ClassRelay/>
            </section>
            <section id="produk">
                <h2>"Semua yang dibutuhkan kelas"</h2>
                <ClassFlow/>
                <div class="features">
                    {FEATURES.into_iter().map(|(symbol,tone,name,description)|view!{
                        <article class=tone><span>{icon(symbol,22)}</span><h3>{name}</h3><p>{description}</p></article>
                    }).collect_view()}
                </div>
            </section>
            <div class="audience">
                { [("guru","info","Untuk guru",TEACHER),("siswa","success","Untuk siswa",STUDENT)].into_iter().map(|(id,tone,title,items)|view!{
                    <section class=tone id=id>
                        <h2>{title}</h2>
                        <ul>{items.into_iter().map(|item|view!{<li>{icon("check",22)}{item}</li>}).collect_view()}</ul>
                    </section>
                }).collect_view() }
            </div>
            <div class="laser-stage" class:paused=move ||laser_paused.get()>
                <sea-laser-flow aria-hidden="true"><canvas></canvas></sea-laser-flow>
                <section class="cta">
                    <Suspense>
                        {move ||if session.active() {
                            view!{
                                <h2>"Lanjutkan aktivitas kelas"</h2>
                                <p>"Lihat pengumuman, materi, dan tugas terbaru di kelas Anda."</p>
                                <a href="/dashboard" class="btn large white">"Buka kelas saya"</a>
                            }.into_any()
                        }else{
                            view!{
                                <h2>"Mulai kelas pertama Anda"</h2>
                                <p>"Buat kelas dalam hitungan menit dan bagikan tautan kelas kepada siswa."</p>
                                <a href="/masuk" class="btn large white">"Buat kelas"</a>
                            }.into_any()
                        }}
                    </Suspense>
                </section>
                <button type="button" class="ib laser-toggle"
                    aria-label=move ||if laser_paused.get(){"Lanjutkan animasi cahaya"}else{"Jeda animasi cahaya"}
                    on:click=move |_|laser_paused.update(|value|*value=!*value)>
                    {move ||icon(if laser_paused.get(){"play"}else{"pause"},18)}
                </button>
            </div>
            <FooterHomeBasic/>
            <DemoDialog/>
        </div>
    }
}
