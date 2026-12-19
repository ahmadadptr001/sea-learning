<div align="center">
  <img src="docs/assets/banner.svg" alt="Sea Learning — Kelas yang rapi, dari materi hingga nilai" width="100%" />
</div>

<br />

<div align="center">

[![Rust](https://img.shields.io/badge/Rust-1.100-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Leptos](https://img.shields.io/badge/Leptos-0.8-0B57D0?style=for-the-badge&logo=rust&logoColor=white)](https://leptos.dev/)
[![Axum](https://img.shields.io/badge/Axum-0.8-146C2E?style=for-the-badge)](https://github.com/tokio-rs/axum)
[![SQLite](https://img.shields.io/badge/SQLite-Lokal-00696B?style=for-the-badge&logo=sqlite&logoColor=white)](https://www.sqlite.org/)
[![Lisensi](https://img.shields.io/badge/Lisensi-Unlicense-B06000?style=for-the-badge)](LICENSE)
[![Bahasa](https://img.shields.io/badge/Bahasa-Indonesia-B3261E?style=for-the-badge)](README.md)

**Platform kelas online untuk guru dan siswa.**  
Materi, tugas, rubrik, kalender, dan buku nilai disatukan dalam satu ruang kelas yang rapi, cepat, dan mudah dipakai.

[Ringkasan](#-tentang-sea-learning) · [Tujuan](#-latar-belakang--tujuan) · [Fitur](#-fitur-utama) · [Peran](#-dua-peran-satu-kelas) · [Alur](#-alur-kolaborasi) · [Arsitektur](#-arsitektur--teknologi) · [Keamanan](#-keamanan--privasi) · [PRD](PRD.md)

</div>

---

## 🌊 Tentang Sea Learning

**Sea Learning** adalah aplikasi web kelas dua peran — **guru** dan **siswa** — yang dibangun dengan Rust dari ujung ke ujung. Halaman dirender di server menggunakan **Leptos SSR**, lalu dihidrasi menjadi interaksi **WebAssembly** di peramban. **Axum** melayani akun, kelas, materi, tugas, penilaian, dan berkas, dengan **SQLite** sebagai penyimpanan lokal.

<table>
<tr>
<td width="50%" valign="top">

### 🎯 Misi

Membuat pekerjaan kelas terasa ringan: guru menghabiskan lebih sedikit waktu mengelola berkas, siswa selalu tahu apa yang harus dikerjakan berikutnya.

</td>
<td width="50%" valign="top">

### ✨ Nilai inti

Satu tempat untuk **materi → tugas → penilaian → nilai**, dengan alur yang konsisten untuk guru maupun siswa dan status yang selalu terbaca.

</td>
</tr>
</table>

<p align="center">
  <img src="public/hero.png" alt="Ilustrasi kartu kelas Sea Learning: materi ekosistem, tugas dikumpulkan, dan nilai 92" width="320" />
</p>

---

## 🧭 Latar Belakang & Tujuan

Guru dan siswa sering memakai banyak alat terpisah untuk satu kelas: grup pesan untuk berkas, formulir untuk tugas, spreadsheet untuk nilai. Akibatnya materi tersebar, tenggat terlewat, penilaian sulit konsisten, dan progres kelas tidak terlihat.

<p align="center">
  <img src="docs/assets/tujuan.svg" alt="Diagram tujuan Sea Learning: empat masalah kelas dan solusinya" width="100%" />
</p>

### Tujuan utama

| Prioritas | Tujuan | Wujud di aplikasi |
| :---: | --- | --- |
| **P0** | Materi terstruktur dan terkontrol | Topik, unggah banyak berkas, status draf / terjadwal / terbit, statistik pembaca |
| **P0** | Tugas lengkap dalam satu layar | Komposer dengan lampiran, tenggat, poin, penerima, rubrik, dan simpan otomatis |
| **P0** | Penyerahan pekerjaan yang mudah | Siswa menambahkan berkas atau tautan, lalu menyerahkan dari satu halaman |
| **P0** | Penilaian konsisten | Rubrik berlevel, komentar pribadi, komentar per kutipan, kembalikan atau minta revisi |
| **P1** | Tenggat selalu terlihat | Kalender bulanan / mingguan / agenda dan daftar tugas lintas kelas |
| **P1** | Rekap nilai kelas | Buku nilai dengan rata-rata, nilai tertinggi, perlu perhatian, ekspor CSV & XLSX |
| **P1** | Kolaborasi anggota kelas | Undangan tautan, kode kelas, guru pendamping, pengelolaan anggota |
| **P2** | Kelas tetap rapi | Arsip dan pemulihan kelas dalam mode baca saja |

---

## 🚀 Fitur Utama

<table>
<tr>
<td width="50%" valign="top">

### 📚 Studio materi
- Struktur topik dan urutan berkas yang bisa diatur
- Unggah banyak berkas sekaligus (hingga 100 MB per berkas)
- Status **Draf**, **Terjadwal**, dan **Terbit**
- Statistik siapa yang sudah membuka materi
- Riwayat versi dan opsi izin unduh

</td>
<td width="50%" valign="top">

### 📝 Komposer tugas
- Judul, editor instruksi, dan lampiran (berkas, tautan, materi kelas)
- Penerima, poin, tenggat, topik, dan rubrik
- Draf tersimpan otomatis
- Tugaskan langsung atau jadwalkan
- Pengaturan pengiriman terlambat dan revisi

</td>
</tr>
<tr>
<td width="50%" valign="top">

### ✅ Penilaian dengan rubrik
- Kriteria berlevel dengan skor terhitung otomatis
- Komentar pribadi dan komentar per kutipan dokumen
- Kembalikan nilai atau minta revisi
- Ringkasan status: diserahkan, belum, terlambat, dinilai
- Daftar **Perlu dinilai** lintas kelas

</td>
<td width="50%" valign="top">

### 📊 Buku nilai
- Rekap seluruh tugas per kelas
- Rata-rata berbobot poin atau bobot sama
- Sorotan **Tertinggi** dan **Perlu perhatian**
- Ekspor nilai ke **CSV** dan **XLSX**
- Halaman **Nilai saya** untuk siswa

</td>
</tr>
<tr>
<td width="50%" valign="top">

### 📅 Kalender & agenda
- Tampilan bulan, minggu, dan agenda
- Seret kartu untuk mengubah urutan atau tanggal (khusus pemilik kelas)
- Dukungan keyboard `Alt + panah`
- Kartu agenda interaktif dengan animasi kertas
- Agenda hanya dari kelas aktif yang diikuti

</td>
<td width="50%" valign="top">

### 📄 Pembaca dokumen
- PDF dirender di peramban dengan **PDF.js**
- Word, Excel, dan PowerPoint dikonversi ke PDF melalui **LibreOffice headless**
- Pindah halaman, zoom, layar penuh, dan navigasi lembar Excel
- Komentar per kutipan teks
- Berkas asli tetap tersimpan utuh

</td>
</tr>
<tr>
<td width="50%" valign="top">

### 💬 Aliran & komunikasi
- Pengumuman kelas dengan lampiran
- Posting otomatis saat materi terbit atau tugas ditugaskan
- Komentar kelas dan komentar pribadi guru–siswa
- Profil anggota dan notifikasi dalam aplikasi
- Notifikasi email melalui SMTP (bila dikonfigurasi)

</td>
<td width="50%" valign="top">

### 🛡️ Akun & keamanan
- Pendaftaran dengan peran guru atau siswa
- Sesi persisten 30 hari atau sesi 12 jam
- Verifikasi dua langkah (TOTP) dan kode pemulihan
- Pemindaian berkas jawaban sebelum disimpan
- Tema terang / gelap dan antarmuka responsif

</td>
</tr>
</table>

---

## 👥 Dua Peran, Satu Kelas

| | **Guru** | **Siswa** |
| --- | --- | --- |
| **Kelas** | Membuat kelas, memilih warna tema, mengundang siswa dan guru pendamping | Bergabung lewat tautan atau kode 5–8 karakter |
| **Materi** | Menyusun topik, mengunggah, menjadwalkan, menerbitkan, memantau pembaca | Membaca materi dan melihat komentar guru |
| **Tugas** | Membuat tugas, rubrik, tenggat, dan penerima | Melihat semua tugas lintas kelas, menyerahkan berkas atau tautan |
| **Penilaian** | Menilai dengan rubrik, memberi komentar, meminta revisi | Menerima nilai, rincian rubrik, dan umpan balik |
| **Nilai** | Buku nilai kelas dan ekspor CSV / XLSX | Halaman **Nilai saya** per mata pelajaran |
| **Kalender** | Agenda semua kelas yang diampu, dapat menyeret jadwal | Agenda dari kelas aktif yang diikuti |
| **Pengelolaan** | Anggota, setelan kelas, arsip, alih kepemilikan | Keluar dari kelas, arsip kelas lama |

---

## 🔄 Alur Kolaborasi

<p align="center">
  <img src="docs/assets/alur.svg" alt="Alur kolaborasi guru dan siswa dalam delapan langkah" width="100%" />
</p>

1. **Guru membuat kelas** dan membagikan tautan atau kode kelas.
2. **Guru menyusun materi per topik**, lalu menerbitkan atau menjadwalkannya.
3. **Guru membuat tugas** dengan lampiran, tenggat, poin, dan rubrik.
4. **Siswa bergabung**, membaca materi, lalu menyerahkan pekerjaan.
5. **Guru menilai** dengan rubrik dan komentar, lalu mengembalikan hasil atau meminta revisi.
6. **Siswa menerima nilai dan umpan balik** di halaman **Nilai saya**.

---

## 🏗️ Arsitektur & Teknologi

<p align="center">
  <img src="docs/assets/arsitektur.svg" alt="Arsitektur Sea Learning: Leptos di browser, Axum di server, SQLite dan berkas lokal" width="100%" />
</p>

### Tumpukan teknologi

| Lapisan | Teknologi | Peran |
| --- | --- | --- |
| **Bahasa** | Rust 2021 | Seluruh server dan antarmuka |
| **Antarmuka** | Leptos 0.8, Leptos Router, WebAssembly | SSR, hidrasi, routing, reaktivitas |
| **Server** | Axum 0.8, Tokio | HTTP, API JSON, unggah multipart, aset statis |
| **Data** | SQLite (rusqlite bundled) | Akun, sesi, kelas, materi, tugas, nilai |
| **Autentikasi** | Argon2, TOTP, SHA-256 | Hash sandi, 2FA, integritas berkas |
| **Dokumen** | PDF.js 6.5, LibreOffice headless | Pratinjau PDF dan konversi Office |
| **Berkas** | ZIP, Quick-XML, Ammonia, PDF-extract | Validasi arsip, sanitasi, ekstraksi teks |
| **Ekspor** | rust_xlsxwriter, csv | Ekspor buku nilai |
| **Notifikasi** | Lettre (SMTP + STARTTLS) | Email notifikasi opsional |
| **Gaya** | SCSS modular, DM Sans, Roboto | Desain tonal ala Material 3 |
| **Pengujian** | Cargo test, Playwright, axe | Unit test, end-to-end, aksesibilitas |

### Struktur proyek

```text
sea-learning/
├── src/
│   ├── app.rs              # Router dan kerangka halaman
│   ├── pages/              # Beranda, masuk, materi, tugas, penilaian, kalender, dll.
│   ├── components/         # Navbar, sidebar, pembaca, lampiran, ikon
│   ├── layouts/            # Layout publik dan dashboard
│   ├── model/              # Tipe data dan perintah
│   └── server/             # Axum, SQLite, akun, kelas, berkas, pratinjau, ekspor
├── style/                  # SCSS modular dan token desain
├── public/                 # Ikon, font, PDF.js, skrip peramban
├── docs/assets/            # Gambar dokumentasi (banner, tujuan, alur, arsitektur)
├── end2end/                # Pengujian Playwright dan fixture
├── scripts/                # Skrip persiapan LibreOffice
├── PRD.md                  # Product Requirements Document lengkap
└── README.md
```

### Prinsip desain

- **Satu aksen biru** `#0B57D0` untuk aksi utama, tautan, dan fokus.
- **Permukaan tonal** bertingkat: halaman `#F8FAFD`, kartu putih, wadah `#F0F4F9`.
- **Status selalu terbaca** lewat warna dan teks: Terbit, Draf, Terlambat, Dinilai, Belum.
- **Tipografi** DM Sans untuk judul dan tombol, Roboto untuk isi.
- **Responsif** dari lebar 320 px hingga 1440 px, dengan panel yang menjadi lembar bawah di ponsel.
- **Aksesibel** — target sentuh 44 px, cincin fokus jelas, dukungan `prefers-reduced-motion`, dan label ARIA.
- **Mode gelap** yang mengikuti preferensi akun atau perangkat.

---

## 🔐 Keamanan & Privasi

| Area | Perlindungan |
| --- | --- |
| **Kata sandi** | Di-hash dengan Argon2; tidak pernah disimpan di penyimpanan peramban |
| **Sesi** | Cookie `HttpOnly`; sesi 30 hari bila "Tetap masuk" aktif, atau 12 jam |
| **Verifikasi dua langkah** | TOTP dengan aplikasi autentikator dan kode pemulihan sekali pakai |
| **Otorisasi** | Hak akses diperiksa di setiap permintaan, termasuk pratinjau dan unduhan |
| **Unggahan jawaban** | Dipindai Microsoft Defender (Windows) atau ClamAV sebelum disimpan; verifikasi SHA-256 |
| **Arsip ZIP** | Maksimal 3 tingkat, 2.000 entri, 100 MB setelah diekstrak, tanpa sandi atau tautan simbolis |
| **Berkas eksekusi** | Kode seperti `.py`, `.rs`, dan `.html` ditampilkan sebagai teks, tidak dijalankan |
| **Privasi kelas** | Komentar pribadi hanya untuk guru dan siswa terkait; siswa tidak melihat alamat akun orang lain |
| **Kelas arsip** | Bersifat baca saja; seluruh penyuntingan dinonaktifkan |

> **Catatan:** tanpa pemindai berkas yang aktif, jawaban siswa tidak disimpan. Pemindaian tidak menjamin semua ancaman terdeteksi — periksa berkas yang tidak dikenal sebelum membukanya.

---

## 📖 Dokumentasi

| Berkas | Isi |
| --- | --- |
| [`PRD.md`](PRD.md) | Product Requirements Document: 19 layar, alur, model data, aturan bisnis, dan sistem desain |
| [`docs/assets/`](docs/assets/) | Gambar dokumentasi: banner, tujuan, alur kolaborasi, dan arsitektur |
| [`src/server/schema.sql`](src/server/schema.sql) | Skema database SQLite |
| [`end2end/`](end2end/) | Pengujian end-to-end Playwright untuk akun, kelas, pembelajaran, pratinjau, dan tampilan |
| [`scripts/`](scripts/) | Skrip pendukung pengembangan |

Di dalam aplikasi, **Pusat Bantuan** (`/bantuan`) menyediakan panduan singkat untuk materi, tugas, penilaian, anggota, kalender, akun, guru, dan siswa.

---

## 📜 Lisensi

Sea Learning dirilis ke domain publik di bawah [**Unlicense**](LICENSE). Anda bebas menyalin, mengubah, mempublikasikan, menggunakan, dan mendistribusikan proyek ini untuk tujuan apa pun.

<div align="center">
  <br />
  <img src="public/icon.png" alt="Logo Sea Learning" width="56" />
  <br />
  <sub>Dibuat dengan ❤️ dan Rust — <strong>Sea Learning</strong></sub>
</div>
