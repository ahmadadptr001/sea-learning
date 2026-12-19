use crate::components::*;
use leptos::{ev, prelude::*};
use leptos_meta::Title;

pub const TOPICS: [(&str, &str, &str, &str); 6] = [
    (
        "materi",
        "upload",
        "Mengunggah materi",
        "Format berkas, ukuran, dan cara mengatur topik.",
    ),
    (
        "tugas",
        "task",
        "Membuat tugas",
        "Tenggat, lampiran, dan rubrik penilaian.",
    ),
    (
        "penilaian",
        "check",
        "Menilai pekerjaan",
        "Memberi nilai dan mengembalikan tugas.",
    ),
    (
        "anggota",
        "user",
        "Mengelola siswa",
        "Mengundang siswa dan mengeluarkan anggota kelas.",
    ),
    (
        "kalender",
        "calendar",
        "Kalender dan tenggat",
        "Sinkronisasi jadwal dan pengingat.",
    ),
    (
        "akun",
        "lock",
        "Akun dan keamanan",
        "Kata sandi dan verifikasi dua langkah.",
    ),
];
const FAQ:[(&str,&str);7]=[
    ("Format berkas apa yang didukung?","Jawaban tugas menerima berbagai jenis berkas hingga 10 MB per berkas, termasuk ZIP tanpa sandi, Python (.py), dan Rust (.rs). Lampiran materi hingga 100 MB dapat berupa PDF, Word, Excel, PowerPoint, CSV, TXT, gambar PNG, JPG atau WebP, video MP4 atau WebM, dan audio MP3."),
    ("Mengapa berkas jawaban belum terlampir?","Server memindai setiap berkas jawaban. Tunggu sampai selesai. Jika berkas ditolak, periksa isinya atau gunakan arsip ZIP tanpa sandi. Jika layanan pemindaian sedang terganggu, pilih Coba lagi."),
    ("Bagaimana cara menghapus komentar?","Tekan ikon tempat sampah pada komentar lalu pilih Hapus. Hanya pengirim yang dapat menghapus komentar pribadi. Guru juga dapat menghapus komentar kelas milik anggota lain. Kelas arsip hanya bisa dibaca."),
    ("Bagaimana cara mengundang siswa ke kelas?","Pilih Bagikan tautan kelas di Beranda atau Aliran. Siswa bisa membuka tautan dan memilih Gabung kelas. Anda juga bisa membagikan kode atau membuat undangan khusus di tab Orang."),
    ("Bisakah siswa mengedit setelah menyerahkan?","Jika guru mengizinkan, perbarui lampiran lalu serahkan kembali. Jika tidak, batalkan penyerahan terlebih dahulu. Pekerjaan yang sudah dinilai hanya dapat direvisi atas permintaan guru."),
    ("Bagaimana cara mengarsipkan kelas?","Sebagai pemilik, buka Opsi kelas pada kartu di Beranda dan pilih Arsipkan kelas. Konfirmasi pilihan Anda. Buka Arsip untuk memulihkannya."),
    ("Bagaimana cara mengekspor nilai?","Sebagai guru, buka tab Nilai atau halaman Pekerjaan siswa. Pilih Ekspor nilai lalu pilih CSV atau XLSX."),
];

#[component]
pub fn HelpPage() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let search = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if let Some(results) = document().get_element_by_id("hasil") {
            results.scroll_into_view();
        }
    };
    view! {
        <Title text="Pusat bantuan · Sea Learning"/>
        <section class="help">
            <h1>"Ada yang bisa kami bantu?"</h1>
            <form class="search help-search" role="search" on:submit=search>
                {icon("search",24)}
                <input type="search" placeholder="Cari artikel bantuan" aria-label="Cari artikel bantuan" on:input=move |ev|query.set(event_target_value(&ev).to_lowercase().trim().into())/>
            </form>
            <div id="hasil" aria-live="polite">
                {move || {
                    let keyword=query.get();
                    let topics=TOPICS.into_iter().filter(|(s,_,t,d)| format!("{s} {t} {d}").to_lowercase().contains(&keyword)).collect::<Vec<_>>();
                    let questions=FAQ.into_iter().filter(|(q,a)|format!("{q} {a}").to_lowercase().contains(&keyword)).collect::<Vec<_>>();
                    let no_result=questions.is_empty() && topics.is_empty();
                    view!{
                        <div class="help-grid">
                            {topics.into_iter().map(|(slug,ic,title,desc)|view!{
                                <a href=format!("/bantuan/{slug}")>{circle(ic,"var(--primary)")}<h2>{title}</h2><p>{desc}</p></a>
                            }).collect_view()}
                        </div>
                        {no_result.then(||empty("Artikel tidak ditemukan","Coba kata kunci lain, misalnya materi atau nilai."))}
                        {(!questions.is_empty()).then(||view!{<section class="faq"><h2>"Pertanyaan umum"</h2>
                            {questions.into_iter().map(|(q,a)|view!{
                                <details name="bantuan"><summary>{q}{icon("down",21)}</summary><p>{a}</p></details>
                            }).collect_view()}
                        </section>})}
                    }
                }}
            </div>
        </section>
    }
}
