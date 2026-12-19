use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_location;

const ARTICLES:[(&str,&str,&[&str]);11]=[
    ("materi","Mengunggah materi",&[
        "Buka tab Materi di kelas Anda dan pilih Buat topik. Pilih topik di panel Struktur materi.",
        "Pilih Unggah materi atau seret satu atau beberapa berkas ke studio. Setiap berkas dapat berukuran hingga 100 MB. Berkas baru disimpan sebagai draf.",
        "Pilih berkas untuk melihat halaman PDF, Word, Excel, atau PowerPoint. Pembuatan pratinjau Office pertama dapat memakan waktu. Gunakan panah untuk berpindah halaman dan angka persentase untuk menyesuaikan lebar. Di ponsel, tekan Daftar materi untuk mengganti berkas.",
        "Pilih Perbesar untuk membaca di layar penuh. Klik halaman lalu tekan panah kiri atau kanan untuk berganti slide. Tekan Home atau End untuk menuju halaman pertama atau terakhir. Bila tersedia, pilih nama lembar di bawah tabel Excel.",
        "Untuk menulis catatan, pilih teks hingga 500 karakter lalu tekan Komentari pilihan. Klik bagian yang disorot untuk melihat komentar. Daftar komentar juga tersedia di bawah halaman terkait. Teks pada gambar hasil pindai tidak dapat dipilih.",
        "Buka Detail untuk mengubah judul dan topik. Aktifkan Terbitkan ke kelas atau tentukan jadwal terbit. Anda dapat menonaktifkan tombol unduh untuk siswa.",
        "Buka Aktivitas untuk melihat siapa yang sudah membaca. Pilih Riwayat untuk mengunduh versi sebelumnya."
    ]),
    ("tugas","Membuat tugas",&[
        "Di kelas, pilih Tugas lalu Buat. Masukkan judul dan instruksi. Tambahkan berkas, tautan, atau materi yang sudah ada.",
        "Pilih penerima, jumlah poin, tenggat, dan topik. Untuk menilai dengan rubrik, tambahkan kriteria dan sesuaikan jumlah poin dengan poin tugas.",
        "Periksa hasil lewat Pratinjau. Klik Tugaskan untuk menerbitkan langsung atau buka panah di sebelahnya untuk menjadwalkan."
    ]),
    ("penilaian","Menilai pekerjaan",&[
        "Pilih Perlu dinilai dan buka tugas. Tekan nilai atau panah di baris siswa untuk membuka pekerjaannya. Nama dan foto siswa membuka profil.",
        "Jika ada rubrik, pilih satu level untuk setiap kriteria. Jika tidak, ketik nilai sesuai jumlah poin tugas. Anda dapat menambahkan komentar pribadi.",
        "Pilih teks pada berkas terbaru, klik Komentari pilihan, lalu tulis masukan yang terkait dengan kutipan tersebut. Siswa dapat membaca komentar itu setelah Anda mengembalikan hasil atau meminta revisi.",
        "Klik Kembalikan untuk membagikan nilai. Pilih Minta revisi bila siswa perlu mengirim versi baru.",
        "Anda dapat menghapus komentar pribadi dan catatan pada dokumen yang Anda tulis. Tekan ikon tempat sampah dan konfirmasi penghapusan. Nilai dan rubrik tetap tersimpan.",
        "Tab Nilai berisi rekap seluruh tugas yang sudah diterbitkan. Nilai yang belum dikembalikan tidak masuk rata-rata. Pilih Ekspor nilai untuk menyimpan CSV atau XLSX."
    ]),
    ("anggota","Mengelola siswa",&[
        "Pilih Bagikan tautan kelas dari kartu di Beranda atau tab Aliran. Siswa bisa membuka tautan dan menekan Gabung kelas. Mereka juga bisa memasukkan kode 5–8 huruf atau angka.",
        "Di tab Orang, buat undangan khusus untuk akun tertentu. Pemilik kelas juga dapat mengundang guru pendamping. Tautan berlaku selama tujuh hari.",
        "Tekan foto atau nama anggota untuk melihat profil dan kelas yang sama-sama Anda ikuti. Guru dapat membuka nilai siswa dari daftar ini.",
        "Pada tab Orang, tandai satu atau beberapa siswa lalu pilih Keluarkan dari kelas. Atur ulang kode kelas agar tautan lama tidak bisa dipakai untuk bergabung kembali.",
        "Buka Opsi kelas untuk keluar dari kelas. Pemilik yang ingin keluar perlu memilih guru pendamping sebagai pengganti. Jika belum ada pendamping, undang dulu lewat tab Orang."
    ]),
    ("kalender","Kalender dan tenggat",&[
        "Kalender hanya menampilkan agenda dari kelas aktif yang Anda ikuti. Pada tampilan Bulan atau Minggu, arahkan kursor ke map biru, ketuk map, atau tekan Tab untuk membuka kartu. Jika ada banyak kegiatan, gunakan tombol panah untuk melihat kartu lainnya.",
        "Pilih kartu untuk melihat waktu, kelas, guru, dan tautan terkait. Anda juga bisa memilih tampilan Agenda untuk membaca kegiatan secara berurutan.",
        "Guru bisa memilih tanggal untuk menambahkan kegiatan. Acara khusus guru hanya muncul pada kalender para guru kelas.",
        "Hanya pemilik kelas yang bisa menyeret kegiatan, tenggat tugas, atau materi ke tanggal lain. Jamnya tetap sama. Untuk mengurutkan agenda pada hari yang sama, seret satu kartu ke atas kartu lain. Di layar sentuh, gunakan pegangan enam titik.",
        "Dengan keyboard, pilih kartu lalu tahan Alt. Panah atas atau bawah mengubah urutan, sedangkan panah kiri atau kanan memindahkan tanggal satu hari.",
        "Periksa zona waktu dan pengingat di Setelan akun. Email tersedia jika pengelola server telah menyiapkan SMTP."
    ]),
    ("akun","Akun dan keamanan",&[
        "Daftar dengan email atau nomor telepon dan pilih peran Anda. Salin sandi kuat yang disarankan atau pilih Pakai sandi sendiri. Simpan kata sandi dan kode pemulihan di tempat aman.",
        "Jika Anda sudah menyimpan sandi untuk situs ini di Chrome, pengelola sandi dapat mengisi email dan sandi saat halaman Masuk dibuka. Pilih akun yang sesuai jika ada beberapa pilihan.",
        "Saat masuk, peran dikenali otomatis. Nonaktifkan Tetap masuk selama 30 hari jika memakai perangkat bersama dan selalu pilih Keluar setelah selesai.",
        "Untuk mengubah kata sandi, buka Setelan, lalu pilih Ubah. Jika lupa kata sandi, gunakan identitas akun dan kode pemulihan. Kode lama hanya berlaku sekali.",
        "Aktifkan verifikasi dua langkah di bagian Keamanan. Masukkan kunci ke aplikasi autentikator Anda dan konfirmasikan kode enam digit. Gunakan Kelola untuk meninjau perangkat yang masuk."
    ]),
    ("guru","Panduan guru",&[
        "Daftar sebagai guru dan masuk dengan akun Anda. Di Beranda, pilih Buat kelas, isi nama dan bagian, lalu pilih warna tema. Warna tampil pada kartu, banner, dan menu kelas yang sedang dibuka. Bagikan tautan di tab Aliran.",
        "Buat topik dan unggah bahan belajar dari tab Materi. Terbitkan materi saat sudah siap. Gunakan Aliran untuk mengumumkan kegiatan.",
        "Buka Tugas untuk memberi pekerjaan. Periksa penyerahan di Perlu dinilai, simpan komentar dan kembalikan hasil. Di akhir semester Anda dapat mengarsipkan kelas dari setelan kelas."
    ]),
    ("siswa","Panduan siswa",&[
        "Buka tautan dari guru, masuk atau daftar sebagai siswa, lalu pilih Gabung kelas. Jika menerima kode, gunakan tombol tambah di beranda.",
        "Buka Materi untuk membaca bahan belajar. Tugas saya mengumpulkan pekerjaan dari semua kelas, termasuk tugas yang terlambat.",
        "Di detail tugas, pilih Tambahkan atau buat. Anda dapat mengunggah berbagai format, termasuk ZIP tanpa sandi, Python (.py), dan Rust (.rs). Batasnya 10 MB per berkas dan 20 lampiran per tugas.",
        "Tunggu sampai pemindaian selesai. Periksa lampiran lalu tekan Serahkan. Jika pemindaian gagal, ikuti pesan di panel unggahan. Buka Nilai saya untuk melihat hasil dan komentar guru.",
        "Tekan nama atau foto anggota untuk melihat profil. Untuk menghapus komentar kelas atau komentar pribadi Anda sendiri, tekan ikon tempat sampah pada komentar lalu pilih Hapus."
    ]),
    ("tentang","Tentang Sea Learning",&["Sea Learning adalah ruang belajar untuk guru dan siswa. Guru dapat menyusun materi, memberikan tugas, dan menilai pekerjaan. Siswa dapat membaca bahan belajar, menyerahkan tugas, dan mengikuti perkembangannya."]),
    ("privasi","Privasi",&[
        "Instalasi ini menyimpan identitas akun, sesi masuk, keanggotaan, materi, pekerjaan, dan nilai di server pengelola. Cookie sesi dipakai agar Anda tetap masuk.",
        "Anggota kelas dapat melihat nama dan foto profil. Guru dapat melihat alamat akun, penyerahan, dan aktivitas membaca siswa di kelasnya. Komentar pribadi hanya tersedia bagi guru kelas dan siswa terkait.",
        "Akun demo berbagi data dengan pengunjung demo lain. Jangan gunakan informasi pribadi di ruang demo. Hubungi pengelola instalasi untuk permintaan terkait data akun."
    ]),
    ("ketentuan","Ketentuan penggunaan",&[
        "Gunakan ruang kelas untuk kegiatan pembelajaran dan bagikan hanya materi yang Anda berhak gunakan. Hormati privasi anggota kelas dan jaga kerahasiaan akun serta kode kelas.",
        "Guru menentukan tenggat, aturan penyerahan, dan kriteria penilaian. Jika Anda memerlukan bantuan terkait tugas, hubungi guru melalui komentar pribadi."
    ]),
];

#[component]
pub fn Article() -> impl IntoView {
    let path = use_location().pathname;
    let session = expect_context::<crate::layouts::public_layout::PublicSession>();
    move || {
        let url = path.get();
        let key = url
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default();
        let Some((_, title, paragraphs)) = ARTICLES.iter().copied().find(|(k, _, _)| *k == key)
        else {
            return crate::app::not_found().into_any();
        };
        view!{
            <Title text=format!("{title} · Sea Learning")/>
            <article class="reading">
                <a class="link" href="/bantuan">"Pusat bantuan"</a>
                <h1>{title}</h1>
                {paragraphs.iter().copied().map(|s|view!{<p>{s}</p>}).collect_view()}
                <div class="actions">
                    <Suspense>{move ||if session.active(){
                        view!{<a class="btn primary" href="/dashboard">"Buka kelas"</a>}.into_any()
                    }else{
                        view!{<a class="btn primary" href="/masuk">"Masuk"</a><a class="btn outline" href="/daftar">"Daftar"</a>}.into_any()
                    }}</Suspense>
                </div>
            </article>
        }.into_any()
    }
}
