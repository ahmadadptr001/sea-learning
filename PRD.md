# PRD — Lumina Classroom

**Product Requirements Document · Platform Pembelajaran Online**

| | |
|---|---|
| **Versi** | 1.0 (Draf untuk ditinjau) |
| **Tanggal** | 13 Desember 2026 |
| **Nama produk** | Lumina Classroom (nama kerja / placeholder) |
| **Bahasa antarmuka** | Bahasa Indonesia |
| **Platform** | Web (desktop-first, artboard desain 1440 px) |
| **Prototipe desain** | https://claude.ai/artifact/JgS5ysbJF35TmydZof114H (19 layar) |
| **Peran pengguna** | Guru, Siswa |

**Cara membaca dokumen ini**

- **[Desain]** — elemen yang benar-benar tergambar di mockup. Teks, angka, dan nama pada bagian ini dikutip dari desain.
- **[Usulan]** — rekomendasi yang belum digambar. Perlu keputusan produk sebelum dibangun.
- **P0 / P1 / P2** — prioritas. P0 wajib untuk rilis pertama, P1 menyusul segera, P2 dapat ditunda.
- Semua data di mockup (nama siswa, tanggal, nilai) adalah data contoh. Beberapa ketidakkonsistenan data contoh dicatat di Bagian 19.

---

## Daftar Isi

1. Ringkasan eksekutif
2. Latar belakang dan masalah
3. Visi, tujuan, non-tujuan, dan metrik
4. Persona dan skenario
5. Ruang lingkup dan fase rilis
6. Arsitektur informasi dan alur pengguna
7. Sistem desain (warna, tipografi, spasi, ikon, komponen)
8. Kerangka aplikasi (app shell)
9. Spesifikasi per halaman (19 halaman)
10. Persyaratan fungsional
11. Persyaratan non-fungsional
12. Model data
13. Peran dan hak akses
14. Status, aturan bisnis, dan rumus
15. Notifikasi
16. Konten dan microcopy
17. Analitik
18. Risiko, asumsi, dan pertanyaan terbuka
19. Isu desain yang diketahui
20. Lampiran

---

## 1. Ringkasan eksekutif

Lumina Classroom adalah platform kelas online tempat guru **mengunggah materi**, **membuat dan menilai tugas**, serta berkomunikasi dengan siswa. Siswa dapat membaca materi, melihat tenggat, menyerahkan pekerjaan, dan memantau nilai dari satu tempat.

Dua kemampuan inti yang diminta sejak awal proyek:

1. **Upload materi** — guru mengunggah PDF, slide, video, dan dokumen, mengaturnya dalam topik, mengatur status terbit, dan melihat siapa yang sudah membuka.
2. **Upload dan pengelolaan tugas** — guru membuat tugas dengan lampiran, tenggat, poin, dan rubrik. Siswa menyerahkan berkas. Guru menilai dengan rubrik dan mengembalikan.

Arah visual: antarmuka aplikasi web profesional berbahasa desain Google Workspace. Ciri khasnya permukaan tonal biru muda, sudut membulat, tombol berbentuk pil, tata letak tiga panel pada layar kerja, dan satu warna aksen biru (`#0B57D0`).

Desain mencakup **19 layar**: 4 halaman publik, 12 halaman guru, dan 3 halaman siswa.

## 2. Latar belakang dan masalah

Guru dan siswa sering memakai banyak alat terpisah untuk satu kelas: grup pesan untuk berkas, formulir untuk tugas, spreadsheet untuk nilai. Akibatnya:

- Materi tersebar dan sulit ditemukan kembali.
- Guru tidak tahu siapa yang sudah membuka materi atau mengerjakan tugas.
- Penilaian tidak konsisten karena tidak ada rubrik baku.
- Siswa melewatkan tenggat karena tidak ada satu daftar tugas terpusat.

Lumina Classroom menyatukan materi, tugas, penilaian, dan kalender dalam satu produk dengan alur yang konsisten.

## 3. Visi, tujuan, non-tujuan, dan metrik

### 3.1 Visi

Kelas yang rapi dari materi hingga nilai: guru menghabiskan lebih sedikit waktu mengelola berkas, siswa selalu tahu apa yang harus dikerjakan berikutnya.

### 3.2 Tujuan

| ID | Tujuan | Prioritas |
|---|---|---|
| G1 | Guru dapat mengunggah dan menerbitkan materi dalam topik yang terstruktur | P0 |
| G2 | Guru dapat membuat tugas lengkap (judul, instruksi, lampiran, poin, tenggat, rubrik) dalam satu layar | P0 |
| G3 | Siswa dapat menyerahkan pekerjaan dengan sedikit langkah dan melihat statusnya | P0 |
| G4 | Guru dapat menilai dengan rubrik, memberi komentar pribadi, dan mengembalikan nilai | P0 |
| G5 | Guru dan siswa melihat semua tenggat di kalender dan daftar tugas | P1 |
| G6 | Guru melihat rekap nilai seluruh kelas dalam buku nilai dan dapat mengekspornya | P1 |
| G7 | Pengelolaan anggota kelas (undang, lihat daftar, hapus) | P1 |
| G8 | Kelas dapat diarsipkan dan dipulihkan | P2 |

### 3.3 Non-tujuan (di luar cakupan versi 1)

- Video conference / kelas langsung.
- Kuis pilihan ganda dengan penilaian otomatis.
- Pembayaran, langganan, dan penagihan.
- Peran admin sekolah dan orang tua.
- Aplikasi seluler native.
- Integrasi sistem informasi akademik sekolah.

### 3.4 Metrik keberhasilan [Usulan]

Angka berikut adalah **hipotesis target** dan perlu divalidasi dengan data awal.

| Metrik | Definisi | Hipotesis target |
|---|---|---|
| Aktivasi guru | Guru membuat kelas dan menerbitkan minimal satu materi dalam 24 jam setelah mendaftar | ≥ 60% |
| Waktu membuat tugas | Median waktu dari membuka komposer hingga menekan "Tugaskan" | ≤ 5 menit |
| Tingkat penyerahan | Persentase tugas yang diserahkan sebelum tenggat | ≥ 80% |
| Waktu menilai | Median waktu menilai satu pekerjaan dengan rubrik | ≤ 3 menit |
| Keterbacaan materi | Persentase siswa yang membuka materi dalam 3 hari setelah terbit | ≥ 70% |
| Retensi guru | Guru aktif mingguan pada minggu ke-4 | ≥ 50% |

## 4. Persona dan skenario

### 4.1 Persona

**Bu Ratna — Guru Sejarah** [Desain: pemilik kelas di mockup]
- Mengajar beberapa kelas (XI-A, XI-B, X-C) dengan sekitar 24 siswa per kelas.
- Kebutuhan: menyusun materi per topik, membuat tugas esai, menilai dengan adil, melihat siapa yang belum mengumpulkan.
- Frustrasi: berkas terkirim lewat banyak kanal, nilai dicatat manual.

**Rani Wijaya — Siswa kelas XI-A** [Desain: akun siswa pada dialog Gabung kelas]
- Mengikuti beberapa mata pelajaran: Sejarah Indonesia, Biologi, Bahasa Inggris.
- Kebutuhan: satu daftar tugas dengan tenggat jelas, akses materi kapan saja, umpan balik yang mudah dibaca.
- Frustrasi: lupa tenggat, bingung mencari materi.

**Admin sekolah dan orang tua** [Usulan, di luar versi 1] — dicatat agar arsitektur data tidak menutup kemungkinan peran ini.

### 4.2 Cerita pengguna utama

| ID | Sebagai | Saya ingin | Agar | Prioritas |
|---|---|---|---|---|
| US-01 | Guru | membuat kelas dengan nama, bagian, mata pelajaran, ruang | siswa dapat bergabung | P0 |
| US-02 | Guru | mengunggah berkas materi dengan tarik-dan-lepas | materi cepat tersedia | P0 |
| US-03 | Guru | mengelompokkan materi dalam topik dan mengatur urutannya | siswa menemukan materi dengan mudah | P0 |
| US-04 | Guru | mengatur status materi (draf, terjadwal, terbit) | saya mengontrol kapan siswa melihatnya | P0 |
| US-05 | Guru | melihat berapa siswa yang sudah membuka materi | saya tahu materi dibaca | P1 |
| US-06 | Guru | membuat tugas dengan lampiran, poin, tenggat, topik, dan rubrik | siswa tahu persis yang diharapkan | P0 |
| US-07 | Guru | melihat daftar pekerjaan siswa dengan status | saya tahu siapa yang belum mengumpulkan | P0 |
| US-08 | Guru | menilai dengan rubrik dan memberi komentar pribadi | penilaian konsisten dan informatif | P0 |
| US-09 | Guru | mengembalikan nilai atau meminta revisi | siswa mendapat umpan balik | P0 |
| US-10 | Guru | melihat dan mengekspor buku nilai | saya dapat membuat laporan | P1 |
| US-11 | Siswa | bergabung ke kelas dengan kode | saya dapat mengikuti kelas | P0 |
| US-12 | Siswa | melihat semua tugas di satu daftar, dikelompokkan menurut tenggat | saya tidak melewatkan tenggat | P0 |
| US-13 | Siswa | menyerahkan berkas dan menandai tugas selesai | guru menerima pekerjaan saya | P0 |
| US-14 | Siswa | membaca materi dan melihat komentar guru | saya belajar dengan jelas | P0 |
| US-15 | Siswa | melihat nilai dan komentar pribadi | saya tahu cara memperbaiki | P1 |
| US-16 | Guru | mengarsipkan kelas lama dan memulihkannya | daftar kelas tetap rapi | P2 |

## 5. Ruang lingkup dan fase rilis

| Fase | Isi | Halaman terkait |
|---|---|---|
| **MVP (P0)** | Akun dan masuk; buat dan gabung kelas; materi (unggah, topik, status terbit); tugas (komposer, daftar); penyerahan siswa; penilaian dengan rubrik; aliran pengumuman | Masuk, Gabung, Dasbor, Aliran, Materi, Komposer, Daftar tugas, Penilaian, Siswa Tugas, Siswa Detail |
| **V1.1 (P1)** | Buku nilai dan ekspor; Orang (undang, kelola); Kalender; Nilai siswa; notifikasi email; setelan akun; Pusat bantuan | Nilai, Orang, Kalender, Siswa Nilai, Profil, Bantuan |
| **V2 (P2)** | Arsip dan pemulihan; setelan kelas lanjutan; pemeriksaan kemiripan; mode gelap; tampilan seluler penuh; peran admin | Arsip, Setelan kelas |

## 6. Arsitektur informasi dan alur pengguna

### 6.1 Peta situs

```
Publik
├── Beranda produk (Landing)
├── Masuk
├── Pusat bantuan
└── Buat dan gabung kelas (dialog)

Aplikasi Guru
├── Beranda (Dasbor)
├── Kalender
├── Perlu dinilai (badge di navigasi)
├── Kelas (per kelas, 5 tab)
│   ├── Aliran
│   ├── Materi (studio unggah)
│   ├── Tugas
│   │   ├── Daftar tugas
│   │   ├── Komposer tugas (buat / ubah)
│   │   └── Penilaian (pekerjaan siswa)
│   ├── Orang
│   ├── Nilai (buku nilai)
│   └── Setelan kelas
├── Arsip (kelas diarsipkan)
└── Setelan akun (profil, preferensi, notifikasi, keamanan)

Aplikasi Siswa
├── Beranda
├── Kalender
├── Tugas saya
│   └── Detail tugas dan penyerahan
├── Nilai saya
├── Kelas terdaftar
├── Arsip
└── Setelan akun
```

### 6.2 Tata letak kanvas desain

Artboard disusun dalam lima baris menurut alur, masing-masing berukuran 1440 px lebar.

| Baris | Isi |
|---|---|
| 1 — Publik | Landing, Masuk, Bantuan, Gabung |
| 2 — Guru (1) | Dasbor, Aliran, Materi (studio), Daftar tugas |
| 3 — Guru (2) | Komposer tugas, Penilaian, Orang, Nilai |
| 4 — Guru (3) | Kalender, Setelan kelas, Profil, Arsip |
| 5 — Siswa | Tugas saya, Detail tugas, Nilai saya |

### 6.3 Alur utama

**Alur A — Guru membuat kelas dan mengunggah materi**
1. Landing → "Coba Lumina" → Masuk (pilih peran Guru).
2. Dasbor → "Buat kelas" → dialog Buat kelas (nama kelas wajib; bagian, mata pelajaran, ruang opsional) → "Buat".
3. Masuk ke kelas → tab Materi → "Buat topik" → "Unggah materi" (atau tarik berkas).
4. Panel progres unggahan muncul di pojok kanan bawah. Setelah selesai, berkas muncul di struktur materi dengan status Draf.
5. Di panel Detail: atur nama, topik, sakelar "Terbitkan ke kelas" → status Terbit.

**Alur B — Guru membuat tugas**
1. Tab Tugas → "Buat" → komposer layar penuh.
2. Isi judul dan instruksi, tambahkan lampiran (unggah, tautan, atau dari materi kelas).
3. Panel kanan: pilih kelas dan siswa, poin, tenggat, topik, rubrik, setelan.
4. "Simpan draf" atau "Tugaskan" (opsi dropdown pada tombol terbagi: jadwalkan).

**Alur C — Siswa bergabung dan menyerahkan**
1. Masuk (peran Siswa) → "Gabung kelas" → masukkan kode → "Gabung".
2. Tugas saya → pilih tugas → Detail tugas.
3. Kartu "Tugas Anda": tambahkan berkas → "Serahkan". Status berubah dari Ditugaskan menjadi Diserahkan.

**Alur D — Guru menilai dan mengembalikan**
1. Tab Tugas → buka tugas → Penilaian.
2. Pilih siswa dari daftar kiri → baca dokumen di tengah (komentar inline).
3. Panel kanan: pilih level rubrik per kriteria → skor total terhitung otomatis → tulis komentar pribadi.
4. "Kembalikan" (nilai terkirim ke siswa) atau "Minta revisi".

**Alur E — Arsip** [Desain: halaman Arsip]
Setelan kelas → "Arsipkan kelas" → kelas pindah ke Arsip (baca saja) → "Pulihkan" mengaktifkannya kembali.

---

## 7. Sistem desain

### 7.1 Prinsip desain

1. **Kerja dulu, hias belakangan.** Layar kerja padat fungsi, bukan dekoratif. Warna dipakai untuk makna (status, kategori, aksi utama).
2. **Satu aksi utama per area.** Tombol biru solid hanya untuk aksi terpenting di layar (Unggah materi, Tugaskan, Kembalikan, Serahkan).
3. **Permukaan bertingkat.** Latar halaman → permukaan putih → wadah tonal. Kedalaman dibentuk oleh warna permukaan, bukan bayangan tebal.
4. **Konsistensi kerangka.** Bilah atas, navigasi kiri, dan tab kelas sama di semua halaman aplikasi.
5. **Status selalu terbaca.** Warna status selalu disertai teks (Terbit, Draf, Belum, Terlambat, Dinilai).

### 7.2 Palet warna

Palet mengikuti struktur tonal ala Material 3: satu warna primer, permukaan netral, dan wadah tonal untuk status.

#### 7.2.1 Primer

| Token | Hex | Penggunaan |
|---|---|---|
| `primary` | `#0B57D0` | Tombol utama, tab aktif, tautan, cincin fokus, ikon aksi, judul tugas siswa, banner Aliran, header kartu kelas pertama, logo |
| `on-primary` | `#FFFFFF` | Teks dan ikon di atas `primary` |
| `primary-container` | `#D3E3FD` | Item navigasi aktif, tombol tonal, chip info, kartu statistik "Diserahkan", level rubrik terpilih, panel "Untuk guru" |
| `on-primary-container` | `#041E49` | Teks di atas `primary-container` |
| `primary-deep` | `#041E49` | Header panel progres unggahan |

#### 7.2.2 Permukaan dan netral

| Token | Hex | Penggunaan |
|---|---|---|
| `surface-page` | `#F8FAFD` | Latar halaman |
| `surface` | `#FFFFFF` | Area kerja utama, kartu, dialog, halaman dokumen |
| `surface-container` | `#F0F4F9` | Toolbar editor, thumbnail berkas, kanvas pratinjau dokumen, kolom komentar, kontrol segmen |
| `surface-container-high` | `#E9EEF6` | Kolom pencarian, jalur progres, chip netral, bingkai pratinjau produk di Landing |
| `divider` | `#E1E3E1` | Garis pemisah, batas panel, garis baris |
| `outline-variant` | `#C4C7C5` | Batas kartu, batas tombol tipis |
| `outline` | `#747775` | Batas field input, batas tombol outline |
| `on-surface` | `#1F1F1F` | Teks utama |
| `on-surface-variant` | `#444746` | Teks sekunder, ikon netral, placeholder |
| `scrim-dialog` | `#DDE3EA` | Latar pudar di belakang dialog Buat/Gabung kelas |

#### 7.2.3 Semantik (status)

| Makna | Wadah | Teks pada wadah | Teks/aksen solid | Dipakai untuk |
|---|---|---|---|---|
| Sukses | `#C4EED0` | `#072711` | `#146C2E` | Terbit, Dinilai, Aktif, status "Ditugaskan" |
| Peringatan | `#FEEFC3` | `#3B2E00` | `#B06000` | Draf, Terlambat, sorotan teks di dokumen, kartu statistik "Terlambat" |
| Galat / bahaya | `#F9DEDC` | `#410E0B` | `#B3261E` | Belum diserahkan, Hapus, badge notifikasi, kartu statistik "Belum" |
| Info | `#D3E3FD` | `#041E49` | `#0B57D0` | Diserahkan, Terjadwal, kartu statistik |
| Netral | `#E9EEF6` | `#1F1F1F` | `#444746` | Informasi umum, "Versi 3", "Draf · tersimpan" |

#### 7.2.4 Keluarga kuning-emas

Desain tidak memakai satu "warna emas" sebagai merek. Rumpun kuning-emas dipakai khusus untuk **peringatan dan perhatian**:

| Token | Hex | Peran |
|---|---|---|
| `gold-container` | `#FEEFC3` | Wadah emas muda: chip Draf/Terlambat, sorotan teks, kartu statistik "Terlambat", kartu fitur "Nilai dengan rubrik" |
| `gold-on-container` | `#3B2E00` | Teks di atas wadah emas muda |
| `amber` | `#B06000` | Ikon slide, titik status Draf, ikon peringatan |
| `gold-deep` | `#8C4A00` | Header kartu kelas ketiga (Bahasa Inggris / X-C), avatar kelas |

> **Pertanyaan terbuka:** jika yang dimaksud adalah aksen emas sebagai warna merek (misalnya untuk lencana prestasi atau penanda "nilai tertinggi"), perlu ditetapkan token baru. Lihat Bagian 18.

#### 7.2.5 Palet kelas dan avatar

Setiap kelas memiliki warna identitas yang dipakai pada header kartu kelas, avatar bulat di navigasi, dan avatar siswa (berputar berurutan).

| Urutan | Hex | Nama | Contoh |
|---|---|---|---|
| 1 | `#0B57D0` | Biru | Sejarah · XI-A |
| 2 | `#146C2E` | Hijau | Sejarah · XI-B, Biologi |
| 3 | `#8C4A00` | Cokelat-emas | Sejarah · X-C, Bahasa Inggris |
| 4 | `#00696B` | Teal | PKn · XII |
| 5 | `#B3261E` | Merah | Avatar siswa ke-5 (tidak untuk kelas) |

Warna putih (`#FFFFFF`) dipakai untuk teks pada semua header berwarna ini.

#### 7.2.6 Warna tipe berkas

| Tipe | Ikon | Hex |
|---|---|---|
| PDF | dokumen | `#B3261E` |
| Slide (PPTX) | presentasi | `#B06000` |
| Video (MP4) | putar | `#146C2E` |
| Dokumen (DOCX) | dokumen | `#0B57D0` |
| Tautan | rantai | `#00696B` |

#### 7.2.7 Warna lain

| Hex | Penggunaan |
|---|---|
| `#747775` | Header kartu kelas yang diarsipkan (abu-abu) |
| `#A8C7FA` | Batas putus-putus kartu berkas yang sedang diunggah (komposer) |
| `#C2E7FF` | Cadangan: wadah aksi utama mengambang (tidak dipakai di versi aplikasi saat ini) |

### 7.3 Kontras warna

Rasio dihitung dengan rumus WCAG 2.x. Target: teks 4,5:1 (AA), komponen UI dan ikon 3:1.

| Pasangan | Latar depan | Latar belakang | Rasio | Target | Hasil |
|---|---|---|---|---|---|
| Teks utama | `#1F1F1F` | `#FFFFFF` | 16.48:1 | AA teks 4,5:1 | Lulus |
| Teks utama | `#1F1F1F` | `#F8FAFD` | 15.76:1 | AA teks 4,5:1 | Lulus |
| Teks sekunder | `#444746` | `#FFFFFF` | 9.39:1 | AA teks 4,5:1 | Lulus |
| Teks sekunder | `#444746` | `#F8FAFD` | 8.98:1 | AA teks 4,5:1 | Lulus |
| Teks sekunder | `#444746` | `#F0F4F9` | 8.51:1 | AA teks 4,5:1 | Lulus |
| Teks sekunder | `#444746` | `#E9EEF6` | 8.06:1 | AA teks 4,5:1 | Lulus |
| Teks/ikon primer | `#0B57D0` | `#FFFFFF` | 6.39:1 | AA teks 4,5:1 | Lulus |
| Teks primer pada surface-container | `#0B57D0` | `#F0F4F9` | 5.78:1 | AA teks 4,5:1 | Lulus |
| Teks pada tombol primer | `#FFFFFF` | `#0B57D0` | 6.39:1 | AA teks 4,5:1 | Lulus |
| Teks pada primary-container | `#041E49` | `#D3E3FD` | 12.57:1 | AA teks 4,5:1 | Lulus |
| Chip sukses | `#072711` | `#C4EED0` | 12.61:1 | AA teks 4,5:1 | Lulus |
| Chip peringatan | `#3B2E00` | `#FEEFC3` | 11.64:1 | AA teks 4,5:1 | Lulus |
| Chip galat | `#410E0B` | `#F9DEDC` | 12.77:1 | AA teks 4,5:1 | Lulus |
| Chip netral | `#1F1F1F` | `#E9EEF6` | 14.15:1 | AA teks 4,5:1 | Lulus |
| Header kartu kelas (biru) | `#FFFFFF` | `#0B57D0` | 6.39:1 | AA teks 4,5:1 | Lulus |
| Header kartu kelas (hijau) | `#FFFFFF` | `#146C2E` | 6.53:1 | AA teks 4,5:1 | Lulus |
| Header kartu kelas (cokelat) | `#FFFFFF` | `#8C4A00` | 6.79:1 | AA teks 4,5:1 | Lulus |
| Header kartu kelas (teal) | `#FFFFFF` | `#00696B` | 6.50:1 | AA teks 4,5:1 | Lulus |
| Header kartu arsip (abu) | `#FFFFFF` | `#747775` | 4.53:1 | AA teks 4,5:1 | Lulus |
| Header toast unggah | `#FFFFFF` | `#041E49` | 16.32:1 | AA teks 4,5:1 | Lulus |
| Teks galat/hapus | `#B3261E` | `#FFFFFF` | 6.54:1 | AA teks 4,5:1 | Lulus |
| Teks status Ditugaskan | `#146C2E` | `#FFFFFF` | 6.53:1 | AA teks 4,5:1 | Lulus |
| Border field (outline) | `#747775` | `#FFFFFF` | 4.53:1 | UI 3:1 | Lulus |
| Ikon PDF | `#B3261E` | `#FFFFFF` | 6.54:1 | UI 3:1 | Lulus |
| Ikon slide | `#B06000` | `#FFFFFF` | 4.65:1 | UI 3:1 | Lulus |
| Ikon video | `#146C2E` | `#FFFFFF` | 6.53:1 | UI 3:1 | Lulus |
| Ikon tautan | `#00696B` | `#FFFFFF` | 6.50:1 | UI 3:1 | Lulus |
| Titik status draf | `#B06000` | `#FFFFFF` | 4.65:1 | UI 3:1 | Lulus |
| Dropzone dashed | `#A8C7FA` | `#F0F4F9` | 1.56:1 | UI 3:1 | **Gagal** |

**Temuan kontras**

- Semua pasangan teks lulus AA. Teks putih pada header abu-abu arsip (`#747775`) lulus tipis (4,53:1) dan sebaiknya digelapkan sedikit jika teks diperkecil.
- **Satu pasangan gagal:** batas putus-putus `#A8C7FA` pada `#F0F4F9` (1,56:1) di kartu berkas yang sedang diunggah pada komposer tugas. Perbaikan yang disarankan: pakai `#747775` untuk batas putus-putus, atau andalkan label teks dan bilah progres sebagai penanda utama.
- Placeholder pada kolom pencarian dan komentar memakai `#444746` (bukan abu-abu bawaan browser) agar lulus AA.

### 7.4 Tipografi

**Keluarga huruf**

| Peran | Font | Bobot | Fallback |
|---|---|---|---|
| Judul, tombol, angka besar, nama kelas | **DM Sans** | 500 (700 dimuat) | Roboto, sans-serif |
| Isi, label, tabel, formulir | **Roboto** | 400, 500 | system-ui, sans-serif |

Letter-spacing judul: `-0.01em` (aplikasi) dan `-0.03em` (judul hero Landing).

**Skala tipografi**

| Peran | Ukuran / tinggi baris | Dipakai di |
|---|---|---|
| Display hero | 64 px / 1,05 | Judul Landing |
| Display bantuan | 52 px | Judul Pusat bantuan |
| Judul section Landing | 44 px (fitur), 48 px (CTA), 36 px (panel peran) | Landing |
| Judul banner kelas | 40 px | Aliran |
| Judul tugas siswa | 32 px | Detail tugas siswa |
| Judul halaman aplikasi | 30 px | Dasbor, Tugas saya, Nilai saya, Arsip, Setelan akun |
| Judul bagian dalam kelas | 28 px | Orang, Penilaian |
| Judul toolbar | 24 px | Studio materi |
| Judul grup tugas | 22 px | Daftar tugas |
| Angka statistik | 36 px | Kartu statistik penilaian |
| Skor penilaian | 44 px (angka) + 18 px (/ 100) | Panel nilai |
| Judul kartu (H3) | 22 / 20 / 18 / 16 px | Kartu kelas, grup setelan, panel |
| Teks isi | 14 px / 1,5 | Antarmuka aplikasi |
| Teks bacaan | 15–17 px / 1,6–1,7 | Instruksi tugas, isi post, dokumen |
| Teks bantu | 12–13 px | Meta, caption, helper |
| Label bagian navigasi | 12 px, bobot 500, huruf kapital, jarak 0,04em | MENGAJAR, KELAS, TERDAFTAR |
| Teks tombol | DM Sans 14 px, bobot 500 | Semua tombol |

### 7.5 Spasi dan grid

- Satuan dasar **4 px**. Nilai yang dipakai: 4, 8, 12, 16, 20, 24, 28, 32, 40, 48, 64, 80.
- Aplikasi: bilah atas **64 px**, navigasi kiri **240–256 px**, area kerja dengan margin kanan dan bawah 16 px dan padding 24 × 28 px.
- Tab kelas: tinggi **52 px**.
- Panel studio materi: struktur **280–300 px**, pratinjau fleksibel (min. 420 px), detail **300–340 px**.
- Panel penilaian: daftar siswa **280–320 px**, dokumen fleksibel (min. 380 px), panel nilai **320–360 px**.
- Komposer tugas: formulir fleksibel (maks. kartu 820 px), panel setelan **340–400 px**.
- Landing dan Bantuan: lebar konten maks. **1280 px**, padding samping 32 px.
- Tinggi baris: 56 px (setelan, buku nilai), 60 px (daftar siswa, daftar umum), 64 px (baris tugas).
- Sel kalender: tinggi minimum 124 px.

### 7.6 Radius sudut

| Radius | Dipakai untuk |
|---|---|
| 4 px | Halaman dokumen pada pratinjau, kotak centang |
| 8 px | Field input, chip status, thumbnail lampiran kecil |
| 12 px | Kartu berkas, item navigasi pohon, kartu level rubrik, segmen |
| 16 px | Post Aliran, kartu mini, panel progres unggahan, panel rubrik |
| 20 px | Kartu kelas, kartu `bx`, kartu statistik |
| 24 px | Area kerja utama, kartu komposer, kartu dokumen, frame pratinjau |
| 28 px | Dialog, kartu fitur Landing, kartu masuk |
| 32 px | Panel peran Landing |
| 36 px | Blok CTA Landing, frame pratinjau produk |
| 999 px | Tombol, kolom pencarian, chip kelas, item navigasi aktif |
| 50% | Avatar, ikon bulat |

### 7.7 Elevasi

| Level | Nilai | Dipakai untuk |
|---|---|---|
| 0 | Tanpa bayangan, hanya batas 1 px (`#E1E3E1` atau `#C4C7C5`) | Kartu daftar, panel |
| 1 | `0 1px 2px rgba(60,64,67,.3), 0 1px 3px 1px rgba(60,64,67,.15)` | Kontrol segmen aktif, halaman dokumen, kartu komposer |
| 3 | `0 4px 8px 3px rgba(60,64,67,.15), 0 1px 3px rgba(60,64,67,.3)` | Panel progres unggahan |
| 4 | `0 8px 24px rgba(60,64,67,.25)` | Dialog Buat/Gabung kelas |

### 7.8 Ikon

- Set ikon garis kustom pada kisi 24 × 24, tebal garis **1,8 px** (ikon berbentuk titik memakai 3 px), ujung dan sambungan membulat, warna `currentColor`.
- Ukuran: 16 (gagang seret), 18 (dalam tombol), 20 (baris), 22 (navigasi), 24 (bilah atas), 26–56 (thumbnail berkas).
- Ikon yang dipakai: menu, cari, tambah, aplikasi (9 titik), notifikasi, folder, dokumen/PDF, slide, video, tautan, tutup, panah bawah, panah kanan, opsi (3 titik), gagang seret (6 titik), unggah, unduh, mata, kalender, tebal, miring, daftar, beranda, tugas (papan klip), orang, setelan (slider), buku (logo), arsip, perbesar, salin, centang.
- Ikon hanya-ikon wajib memiliki `aria-label`.

### 7.9 Komponen

| Komponen | Spesifikasi [Desain] |
|---|---|
| **Bilah atas** | Tinggi 64 px. Menu, logo, pemilih kelas, pencarian, aksi kanan, avatar |
| **Pemilih kelas** | Chip pil 44 px, batas `#C4C7C5`, teks "Sejarah Indonesia · XI-A" + panah bawah |
| **Kolom pencarian** | Pil 48 px, latar `#E9EEF6`, ikon cari + input, maks. 560–720 px |
| **Tombol ikon** | Bulat 44 px, ikon 22 px, warna `#444746` |
| **Tombol terisi (filled)** | Pil 44 px, latar `#0B57D0`, teks putih. Varian besar 52 px di Landing |
| **Tombol tonal** | Latar `#D3E3FD`, teks `#041E49` (filter aktif, tampilan "Bulan") |
| **Tombol outline** | Pil 44 px, batas `#747775`, teks `#0B57D0`, latar putih |
| **Tombol teks** | Tanpa batas dan latar, teks `#0B57D0` |
| **Tombol terbagi** | "Tugaskan" + panah; radius kiri dan kanan berpisah, garis putih transparan di tengah |
| **Chip status** | Tinggi 24 px, radius 8 px, teks 12 px/500. Warna: sukses, info, peringatan, galat, netral |
| **Field outline** | Tinggi min. 56 px, batas `#747775`, radius 8 px, label melayang 12 px di tepi atas dengan latar putih |
| **Sakelar** | 52 × 32 px, aktif `#0B57D0` dengan kenop putih di kanan; mati `#E1E3E1` dengan batas dalam `#747775` dan kenop abu di kiri |
| **Kontrol segmen** | Wadah `#F0F4F9`, radius 12 px, padding 4 px; segmen aktif putih dengan bayangan level 1 |
| **Tab kelas** | Tinggi 52 px, garis bawah 3 px `#0B57D0` pada tab aktif, teks DM Sans 14 px |
| **Item navigasi** | Pil 44 px; aktif `#D3E3FD` + teks `#041E49`; lencana jumlah rata kanan |
| **Avatar** | Bulat; ukuran 28, 32, 36, 40, 96 px; huruf awal putih di atas warna kelas |
| **Kartu kelas** | Radius 20 px, header berwarna (min. 104 px) berisi nama dan bagian, badan "Tugas berikutnya", footer ikon Tugas dan Materi |
| **Kartu berkas (grid)** | Latar `#F0F4F9`, radius 16 px, thumbnail putih 120 px, ikon tipe 56 px |
| **Kartu lampiran** | Batas `#C4C7C5`, radius 12 px, thumbnail 56–64 px, nama (ellipsis) + meta, tombol hapus |
| **Dropzone** | Batas 2 px putus-putus `#A8C7FA`, latar `#F0F4F9`, radius 24 px, ikon unggah dalam lingkaran 64 px |
| **Panel progres unggahan** | Lebar 340 px, header `#041E49`, baris berkas dengan bilah progres 4 px |
| **Bilah progres** | Jalur `#E9EEF6`, isi `#0B57D0`; tinggi 4 / 6 / 8 px |
| **Pratinjau dokumen** | Kanvas `#F0F4F9`, halaman putih maks. 520 px, bayangan level 1, sorotan `#FEEFC3`, balon komentar `#F0F4F9` |
| **Kartu statistik** | Radius 20 px, latar tonal, label 13 px, angka 36 px, keterangan 12 px |
| **Kartu level rubrik** | Radius 12 px; terpilih: batas 2 px `#0B57D0` + latar `#D3E3FD` |
| **Baris daftar** | Flex, tinggi min. 60 px, garis bawah `#E1E3E1`; terpilih `#D3E3FD` radius 12 px |
| **Grid buku nilai** | Kolom: 240 px (nama) + 4 kolom nilai fleksibel + 110 px (rata-rata); gulir horizontal min. 820 px |
| **Grid kalender** | 7 kolom, hari Senin–Minggu, sel min. 124 px, hari ini = lingkaran biru 28 px |
| **Dialog** | Lebar maks. 520 px, radius 28 px, padding 32 px, bayangan level 4 |
| **Banner info** | Latar `#F0F4F9`, radius 16 px, ikon + satu kalimat |
| **Baris akordeon** | Tinggi 60 px, pertanyaan + panah bawah, garis bawah `#E1E3E1` |
| **Toolbar editor** | Latar `#F0F4F9`, tombol 40 px: gaya teks, tebal, miring, daftar, tautan, unggah |

**Keadaan komponen (state)** [Usulan]

| State | Aturan |
|---|---|
| Hover | Lapisan 8% `on-surface` di atas permukaan |
| Fokus | Cincin 2 px `#0B57D0` dengan offset 2 px; tidak boleh dihilangkan |
| Ditekan | Lapisan 12% `on-surface` |
| Nonaktif | Opasitas 38%, tanpa interaksi |
| Memuat | Skeleton `#E9EEF6` pada area konten; tombol menampilkan spinner dan tetap pada ukuran semula |
| Galat | Batas field `#B3261E`, teks bantu `#B3261E` dengan ikon peringatan |

### 7.10 Responsif

Desain dibuat pada lebar **1440 px**. Perilaku yang sudah tertanam pada tata letak [Desain]:

- Kerangka memakai flex-wrap: navigasi kiri turun ke atas konten pada layar sempit.
- Panel tiga kolom bertingkat ke satu kolom bila lebar tidak cukup.
- Buku nilai dan kalender memiliki gulir horizontal sendiri (lebar minimum 820 px dan 760 px).
- Grid kartu memakai `auto-fit` dengan lebar minimum 180–300 px.

Breakpoint yang diusulkan [Usulan]:

| Kelas | Lebar | Perilaku |
|---|---|---|
| Compact | < 600 px | Navigasi menjadi laci modal (tombol menu), satu panel per layar, detail materi dan panel nilai menjadi lembar bawah |
| Medium | 600–1023 px | Navigasi laci yang dapat dilipat, dua panel |
| Expanded | 1024–1439 px | Navigasi tetap, tiga panel dengan lebar minimum |
| Large | ≥ 1440 px | Seperti desain |

### 7.11 Aksesibilitas

- Target sentuh minimal **44 × 44 px** untuk semua kontrol interaktif. Pengecualian yang perlu diperbaiki: chip filter pada daftar siswa penilaian (36 px) dan tombol "Edit" rubrik (36 px).
- Chip status berukuran 24 px bukan kontrol, sehingga tidak terkena aturan target sentuh.
- Status tidak pernah disampaikan hanya lewat warna; selalu ada teks.
- Semua tombol hanya-ikon memiliki `aria-label` (Menu, Buat, Aplikasi, Notifikasi, Unduh, Perbesar, dll.).
- Atribut `lang="id"`. Hierarki judul berurutan (satu H1 per halaman).
- Urutan fokus: bilah atas → navigasi → tab → konten → panel kanan.
- Semua input memiliki label (label melayang) dan teks bantu bila ada format khusus.
- Hormati `prefers-reduced-motion`.
- Pratinjau dokumen harus dapat dibaca pembaca layar (teks nyata, bukan gambar) [Usulan].

### 7.12 Gerak [Usulan]

| Interaksi | Durasi | Kurva |
|---|---|---|
| Hover, fokus | 100 ms | linear |
| Buka/tutup laci, panel | 250 ms | `cubic-bezier(.2,0,0,1)` |
| Panel progres unggahan masuk | 200 ms (geser naik + pudar) | `cubic-bezier(.2,0,0,1)` |
| Dialog masuk | 200 ms (skala 0,96 → 1 + pudar) | `cubic-bezier(.2,0,0,1)` |
| Progres unggahan | Deterministik, tanpa animasi dekoratif | — |

---

## 8. Kerangka aplikasi (app shell)

Semua halaman aplikasi (halaman 5–19) berbagi kerangka yang sama.

### 8.1 Bilah atas (tinggi 64 px)

Dari kiri ke kanan:

1. Tombol **Menu** (buka/tutup navigasi).
2. **Logo**: kotak biru 32 px radius 10 px berisi ikon buku putih + teks "Lumina Classroom" (DM Sans 20 px).
3. **Pemilih kelas**: "Sejarah Indonesia · XI-A" + panah bawah. *Hanya tampil pada halaman di dalam kelas.*
4. **Kolom pencarian**: placeholder "Cari materi, tugas, dan siswa".
5. Ruang fleksibel.
6. Tombol **Buat** (tambah), **Aplikasi** (kisi 9 titik), **Notifikasi** (lonceng dengan lencana merah angka **3**).
7. **Avatar** pengguna (huruf "R", biru, 36 px).

### 8.2 Navigasi kiri

**Mode guru**

| Bagian | Item |
|---|---|
| Utama | Beranda, Kalender |
| MENGAJAR | Perlu dinilai (lencana **6**) |
| KELAS | Sejarah · XI-A, Sejarah · XI-B, Sejarah · X-C, PKn · XII (avatar bulat berwarna kelas) |
| Bawah (setelah pemisah) | Arsip, Setelan |

**Mode siswa**

| Bagian | Item |
|---|---|
| Utama | Beranda, Kalender, Tugas saya (lencana **4**), Nilai saya |
| TERDAFTAR | Sejarah Indonesia, Biologi, Bahasa Inggris |
| Bawah | Arsip, Setelan |

Item aktif: pil `#D3E3FD`, teks `#041E49`, bobot 500.

### 8.3 Tab kelas

Hanya pada halaman di dalam kelas: **Aliran · Materi · Tugas · Orang · Nilai**, lalu di kanan chip **"Kode kelas · x7k2m9q"** dengan ikon salin.

### 8.4 Area kerja

Permukaan putih, radius 24 px, margin kanan dan bawah 16 px, di atas latar `#F8FAFD`.

---

## 9. Spesifikasi per halaman

Setiap halaman dijelaskan dengan format yang sama: properti, tata letak, komponen UI, isi konten (teks aktual desain), interaksi dan state, serta aturan bisnis. Nama berkas mengikuti artboard pada prototipe; tiga berkas awal (`Main`, `Materi`, `Tugas`) mempertahankan nama lama meski isinya kini Studio materi, Komposer tugas, dan Penilaian.

---

### 9.1 Beranda produk (Landing)

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Landing.dc.html` · 1440 × 1900 |
| Peran | Publik (calon guru, siswa, sekolah) |
| Tujuan | Menjelaskan nilai produk dan mengarahkan ke Masuk / Buat kelas |
| Kerangka | Tanpa app shell; header sendiri |

**Tata letak (atas ke bawah)**

1. **Header** (maks. 1280 px): logo, empat tautan navigasi, spasi, "Masuk", "Coba Lumina".
2. **Hero** dua kolom (`auto-fit`, min. 340 px): teks kiri, pratinjau produk kanan.
3. **Fitur**: judul tengah + 4 kartu tonal sejajar.
4. **Panel peran**: dua panel besar berdampingan (Guru, Siswa).
5. **Blok CTA** biru penuh, rata tengah.
6. **Footer** 4 kolom.

**Komponen UI**

- Tombol navigasi teks (`#444746`), tombol "Coba Lumina" terisi.
- Hero: judul 64 px, paragraf 20 px, dua tombol 52 px.
- Frame pratinjau: latar `#E9EEF6`, radius 36 px, berisi kartu putih radius 24 px dengan judul "Kelas saya" dan grid 4 kartu mini kelas.
- Kartu fitur: tinggi min. 240 px, radius 28 px, lingkaran putih 52 px berisi ikon, judul 22 px, deskripsi.
- Panel peran: radius 32 px, judul 36 px, daftar 4 poin dengan ikon centang.
- Blok CTA: latar `#0B57D0`, radius 36 px, tombol putih.

**Isi konten**

| Elemen | Teks |
|---|---|
| Navigasi | Produk · Untuk guru · Untuk siswa · Bantuan · Masuk · Coba Lumina |
| Judul hero | Kelas yang rapi, dari materi hingga nilai. |
| Sub-judul | Unggah materi, bagikan tugas, dan beri umpan balik dalam satu tempat yang cepat dan mudah dipakai. |
| Tombol hero | Mulai sekarang · Lihat demo |
| Judul pratinjau | Kelas saya |
| Kartu mini | Sejarah — XI-A · Bu Ratna (`#0B57D0`); Biologi — XI-A · Pak Dimas (`#146C2E`); Bahasa Inggris — XI-A · Bu Sari (`#8C4A00`); PKn — XI-A · Pak Eko (`#00696B`). Tiap kartu: "Tugas berikutnya · 20 Des" |
| Judul fitur | Semua yang dibutuhkan kelas |
| Fitur 1 (biru) | **Unggah materi** — Susun berkas dalam topik, atur status terbit, dan lihat siapa yang sudah membuka. |
| Fitur 2 (hijau) | **Kelola tugas** — Tetapkan tenggat, lampirkan berkas, dan terima pekerjaan siswa. |
| Fitur 3 (kuning) | **Nilai dengan rubrik** — Beri nilai konsisten dengan rubrik dan komentar pribadi. |
| Fitur 4 (merah muda) | **Kelas yang terhubung** — Aliran pengumuman, kalender, dan buku nilai dalam satu tempat. |
| Panel "Untuk guru" | Unggah dan atur materi per topik · Buat tugas dengan rubrik · Nilai dan kembalikan dengan cepat · Pantau kemajuan seluruh kelas |
| Panel "Untuk siswa" | Lihat tugas dan tenggat di satu tempat · Serahkan pekerjaan dalam satu ketukan · Baca materi kapan saja · Pantau nilai dan umpan balik |
| CTA | **Mulai kelas pertama Anda** — Buat kelas dalam hitungan menit dan undang siswa dengan satu kode. · Tombol: Buat kelas |
| Footer | Lumina · **Produk:** Materi, Tugas, Penilaian · **Sumber:** Bantuan, Panduan guru, Panduan siswa · **Perusahaan:** Tentang, Privasi, Ketentuan |

**Interaksi dan state**

- "Masuk" dan "Coba Lumina" → halaman Masuk. "Mulai sekarang" dan "Buat kelas" → Masuk dengan peran Guru terpilih. "Lihat demo" → video atau tur interaktif [Usulan].
- Navigasi "Untuk guru" dan "Untuk siswa" menggulir ke panel peran.
- Tautan footer membuka halaman statis; "Bantuan" → Pusat bantuan.

**Catatan**

- Tidak ada bagian harga, testimoni, atau logo pelanggan karena belum ada data nyata. Jangan tambahkan klaim angka tanpa sumber.
- Judul ditulis satu kalimat dengan koma; pertahankan agar tetap terbaca dalam dua baris pada 1440 px.

---

### 9.2 Masuk

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Masuk.dc.html` · 1440 × 820 |
| Peran | Semua |
| Tujuan | Autentikasi dan pemilihan peran |

**Tata letak:** kartu tunggal di tengah vertikal dan horizontal; baris tautan kecil di bawah kartu.

**Komponen UI**

- Kartu lebar maks. 450 px, radius 28 px, batas `#C4C7C5`, padding 48/40/36 px.
- Logo mark 48 px (radius 14 px).
- Field outline "Email atau nomor telepon".
- Dua kartu pilihan peran sejajar (terpilih: batas 2 px biru + latar `#F0F4F9`).
- Tombol teks "Buat akun", tombol terisi "Berikutnya" rata kanan.

**Isi konten**

| Elemen | Teks |
|---|---|
| Judul | Masuk |
| Sub-judul | Gunakan akun Lumina Anda |
| Label field | Email atau nomor telepon (nilai contoh: nama@sekolah.id) |
| Tautan | Lupa email? |
| Label peran | Saya masuk sebagai |
| Pilihan peran | **Guru** — Mengelola kelas (terpilih) · **Siswa** — Mengikuti kelas |
| Tombol | Buat akun · Berikutnya |
| Tautan bawah | Bahasa Indonesia · Bantuan · Privasi · Ketentuan |

**Interaksi dan state**

- Alur dua langkah: (1) identitas dan peran → "Berikutnya" → (2) kata sandi [Usulan, belum didesain].
- Validasi: format email atau nomor telepon; galat ditampilkan di bawah field dengan warna `#B3261E`.
- Setelah masuk: Guru → Dasbor guru; Siswa → Tugas saya.
- "Buat akun" → alur pendaftaran [Usulan].

**Belum didesain:** langkah kata sandi, pendaftaran, pemulihan akun, verifikasi dua langkah, galat kredensial.

---

### 9.3 Pusat bantuan

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Bantuan.dc.html` · 1440 × 1300 |
| Peran | Publik dan pengguna masuk |
| Tujuan | Swalayan: menjawab pertanyaan umum |

**Tata letak:** header yang sama dengan Landing → blok pencarian tengah → grid 6 kartu topik → daftar pertanyaan umum.

**Komponen UI:** kolom pencarian pil 56 px (maks. 640 px); kartu topik (radius 24 px, ikon dalam lingkaran biru 40 px); baris akordeon.

**Isi konten**

| Elemen | Teks |
|---|---|
| Judul | Ada yang bisa kami bantu? |
| Placeholder | Cari artikel bantuan |
| Kartu 1 | **Mengunggah materi** — Format berkas, ukuran, dan cara mengatur topik. |
| Kartu 2 | **Membuat tugas** — Tenggat, lampiran, dan rubrik penilaian. |
| Kartu 3 | **Menilai pekerjaan** — Memberi nilai dan mengembalikan tugas. |
| Kartu 4 | **Mengelola siswa** — Mengundang dan menghapus anggota kelas. |
| Kartu 5 | **Kalender dan tenggat** — Sinkronisasi jadwal dan pengingat. |
| Kartu 6 | **Akun dan keamanan** — Kata sandi dan verifikasi dua langkah. |
| Judul FAQ | Pertanyaan umum |
| FAQ | Format berkas apa yang didukung? · Bagaimana cara mengundang siswa ke kelas? · Bisakah siswa mengedit setelah menyerahkan? · Bagaimana cara mengarsipkan kelas? · Bagaimana cara mengekspor nilai? |

**Interaksi dan state**

- Pencarian menampilkan saran saat mengetik dan halaman hasil [Usulan].
- Baris FAQ dapat dibuka/ditutup (panah berputar); satu terbuka pada satu waktu [Usulan].
- Artikel bantuan memakai tata letak artikel satu kolom [Usulan].

---

### 9.4 Buat dan gabung kelas (dialog)

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Gabung.dc.html` · 1440 × 820 |
| Peran | Guru (Buat kelas), Siswa (Gabung kelas) |
| Tujuan | Membuat kelas baru atau bergabung dengan kode |

**Tata letak:** latar pudar `#DDE3EA`; dua dialog berdampingan (dan bertingkat pada layar sempit). Pada produk, satu dialog tampil sesuai peran dan pintu masuknya.

**Dialog "Buat kelas"** (guru)

| Field | Wajib | Contoh |
|---|---|---|
| Nama kelas | Ya (*) | Sejarah Indonesia |
| Bagian | Tidak | XI-A |
| Mata pelajaran | Tidak | Sejarah |
| Ruang | Tidak | Ruang 204 |

Tombol: **Batal** (teks) · **Buat** (terisi).

**Dialog "Gabung kelas"** (siswa)

- Baris akun: avatar "R" 40 px, **Rani Wijaya**, rani@sekolah.id.
- Teks: "Minta kode kelas kepada guru Anda, lalu masukkan di sini."
- Field **Kode kelas** (contoh: x7k2m9q).
- Teks bantu: "Kode terdiri dari 5 hingga 8 huruf atau angka, tanpa spasi."
- Tombol: **Batal** · **Gabung**.

**Interaksi dan state**

- "Buat" aktif hanya bila Nama kelas terisi. Setelah dibuat: pindah ke kelas baru (tab Aliran) dan kode kelas dibuat otomatis.
- "Gabung" aktif bila kode 5–8 karakter alfanumerik. Kode salah → galat "Kode kelas tidak ditemukan"; kode benar → pindah ke kelas.
- Dialog dapat ditutup dengan Esc atau "Batal"; fokus kembali ke tombol pemicu.

---

### 9.5 Dasbor guru (Beranda)

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Dasbor.dc.html` · 1440 × 940 |
| Peran | Guru |
| Tujuan | Ringkasan semua kelas, pekerjaan yang perlu dinilai, dan agenda |
| Kerangka | App shell tanpa pemilih kelas dan tanpa tab; navigasi aktif: Beranda |

**Tata letak:** judul halaman + tombol → dua kolom: grid kartu kelas (kiri, fleksibel) dan dua kartu samping (kanan, 320 px).

**Isi konten**

| Elemen | Teks |
|---|---|
| Judul | Selamat pagi, Bu Ratna |
| Sub-judul | Minggu, 13 Desember |
| Tombol | Buat kelas (terisi, ikon tambah) |
| Kartu kelas 1 | Sejarah Indonesia · Kelas XI-A · "Esai: Dampak Sumpah Pemuda" · Tenggat 20 Des |
| Kartu kelas 2 | Sejarah Indonesia · Kelas XI-B · "Laporan Fotosintesis" · Tenggat 18 Des |
| Kartu kelas 3 | Sejarah Indonesia · Kelas X-C · "Kuis Mandiri Bab 3" · Tenggat 15 Des |
| Kartu kelas 4 | PKn · Kelas XII · "Diskusi Pancasila" · Tenggat 21 Des |
| Footer kartu | Ikon Tugas, ikon Materi |
| Kartu "Perlu dinilai" | Esai: Dampak Sumpah Pemuda — XI-A — **12** · Laporan Fotosintesis — XI-B — **5** · Kuis Mandiri Bab 3 — X-C — **3** |
| Kartu "Agenda minggu ini" | **15 DES** Kuis Bab 3 (XI-A) · **20 DES** Esai Sumpah Pemuda (Tenggat) · **22 DES** Peta Konsep (Tenggat) |

**Interaksi dan state**

- Kartu kelas → Aliran kelas tersebut. Ikon Tugas → tab Tugas; ikon Materi → tab Materi.
- Baris "Perlu dinilai" → Penilaian tugas tersebut.
- Baris agenda → detail tugas atau Kalender.
- State kosong: tanpa kelas → ilustrasi sederhana + "Buat kelas pertama Anda" [Usulan].

---

### 9.6 Aliran

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Aliran.dc.html` · 1440 × 1000 |
| Peran | Guru (dan siswa dengan hak terbatas) |
| Tujuan | Umpan kegiatan kelas: pengumuman, materi baru, tugas baru, komentar |
| Kerangka | App shell + tab kelas (Aliran aktif) |

**Tata letak:** banner kelas → dua kolom: umpan (kiri, fleksibel) dan panel samping 260 px.

**Komponen UI**

- **Banner** biru `#0B57D0`, radius 20 px, tinggi min. 180 px, teks putih rata bawah-kiri.
- **Pembuat pengumuman**: avatar + teks "Umumkan sesuatu ke kelas Anda" + tombol Lampirkan dan Tautan.
- **Post**: avatar atau ikon bulat, nama, waktu, menu opsi, isi, lampiran, kolom komentar.
- **Panel samping**: kartu "Kode kelas" dan kartu "Mendatang".

**Isi konten**

| Elemen | Teks |
|---|---|
| Banner | **Sejarah Indonesia** — Kelas XI-A · Semester 1 |
| Post 1 (12 Des, Bu Ratna) | "Selamat pagi. Materi Bab 3 sudah terbit. Silakan baca sebelum pertemuan hari Rabu." + lampiran *Bab 3 — Pergerakan Nasional.pdf* (PDF · 2,4 MB) + kolom "Tambahkan komentar kelas" |
| Post 2 (10 Des, otomatis) | Bu Ratna memposting tugas baru: Esai: Dampak Sumpah Pemuda — "Tenggat 20 Des, 23.59" |
| Post 3 (8 Des, otomatis) | Bu Ratna memposting materi baru: Slide Kebangkitan Nasional — "Topik: Pergerakan Nasional" |
| Kartu "Kode kelas" | x7k2m9q (28 px, biru) |
| Kartu "Mendatang" | Esai: Dampak Sumpah Pemuda — Tenggat 20 Des · Peta Konsep Proklamasi — Tenggat 22 Des |

**Interaksi dan state**

- Post otomatis dibuat sistem saat materi diterbitkan atau tugas ditugaskan.
- Guru dapat menyematkan, mengedit, dan menghapus pengumuman (menu opsi).
- Komentar kelas terlihat oleh semua anggota; aturan siapa yang boleh memposting diatur di Setelan kelas (bagian Aliran).
- Urutan: terbaru di atas; pemuatan bertahap saat menggulir [Usulan].

---

### 9.7 Materi — studio unggah

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Main.dc.html` · 1440 × 960 |
| Peran | Guru (siswa melihat versi baca saja [Usulan]) |
| Tujuan | Mengunggah, mengatur, mempratinjau, dan menerbitkan materi |
| Kerangka | App shell + tab kelas (Materi aktif) |

**Tata letak:** toolbar → tiga panel sejajar: **Struktur materi** (kiri), **Pratinjau** (tengah), **Detail** (kanan). Panel progres unggahan melayang di pojok kanan bawah.

**Toolbar:** breadcrumb "Materi › Pergerakan Nasional"; judul "Bab 3 — Pergerakan Nasional"; tombol "Buat topik" (outline) dan "Unggah materi" (terisi, ikon unggah).

**Panel Struktur materi**

- Header "Struktur materi" + tombol tambah topik.
- Topik berupa baris dengan panah, nama, jumlah, menu opsi. Di bawah tiap topik: baris berkas dengan gagang seret, ikon tipe berwarna, nama (ellipsis), titik status.
- Legenda: ● Terbit (hijau) · ● Draf (kuning) · ● Terjadwal (biru).

| Topik | Berkas (tipe, status) |
|---|---|
| **Pergerakan Nasional** (4) | Bab 3 — Pergerakan Nasional (PDF, Terbit, **terpilih**) · Slide Kebangkitan Nasional (slide, Terbit) · Pidato Sumpah Pemuda (video, Terbit) · Catatan Bacaan (dokumen, Draf) |
| **Proklamasi** (3) | Naskah Proklamasi (PDF, Terbit) · Wawancara Saksi Sejarah (video, Terjadwal) · Lembar Kerja (dokumen, Draf) |
| **Orde Baru** (2) | Slide Pengantar (slide, Draf) · Daftar Bacaan (PDF, Draf) |

**Panel Pratinjau**

- Header: ikon PDF, "Bab 3 — Pergerakan Nasional.pdf", chip **Terbit**, tombol Perbesar / Unduh / Lihat pembaca.
- Halaman dokumen: label "BAB 3", judul "Pergerakan Nasional", paragraf: "Awal abad ke-20 menandai lahirnya kesadaran baru di kalangan terpelajar bumiputra. Organisasi modern mulai menggantikan perlawanan bersenjata." Kalimat tersorot kuning: "Budi Utomo, yang berdiri pada 1908, dianggap tonggak pertama pergerakan nasional." Komentar **Bu Ratna · 09.12**: "Tekankan peran Budi Utomo sebagai titik awal." Sisa halaman berupa garis kerangka teks.
- Pager: panah sebelumnya, "Halaman 3 dari 12", panah berikutnya.

**Panel Detail**

- Segmen: **Detail** (aktif) · Aktivitas.
- Field: Nama = "Bab 3 — Pergerakan Nasional"; Topik = "Pergerakan Nasional" (dropdown).
- Sakelar: **Terbitkan ke kelas** — "Terbit sejak 12 Des" (aktif); **Izinkan unduhan** — "Siswa dapat menyimpan berkas" (aktif).
- Bilah: **Sudah dibuka** — "21 dari 24 siswa" (87%).
- Info: Ukuran 2,4 MB · Diunggah oleh Bu Ratna · 12 Des · Versi v3 · Riwayat.
- Tindakan berbahaya: tautan merah "Hapus materi".

**Panel progres unggahan:** header biru tua "Mengunggah 2 berkas" + tombol tutup; baris: *Lembar Kerja Sumpah Pemuda.pdf* (64%), *Peta Konsep Pergerakan.pptx* (28%).

**Interaksi dan state**

- Unggah: tombol "Unggah materi" atau seret berkas ke area struktur/pratinjau. Banyak berkas sekaligus didukung; tiap berkas memiliki progres sendiri, dapat dibatalkan, dan dicoba ulang bila gagal.
- Berkas baru masuk ke topik terpilih dengan status **Draf**.
- Seret gagang untuk mengubah urutan berkas dan memindahkannya antar topik.
- Mengubah status lewat sakelar: Draf → Terbit. "Terjadwal" memerlukan tanggal dan jam [Usulan: pemilih jadwal di bawah sakelar].
- Pratinjau menyesuaikan tipe: PDF/dokumen (halaman), slide (carousel), video (pemutar), tautan (kartu tautan).
- Siswa yang membuka materi tercatat untuk statistik "Sudah dibuka".
- Hapus materi memerlukan konfirmasi dan dapat dibatalkan 10 detik [Usulan].

**Aturan bisnis:** hanya berkas berstatus Terbit yang terlihat siswa; materi Terjadwal terbit otomatis pada waktunya; versi lama tersimpan (riwayat versi).

---

### 9.8 Daftar tugas

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `DaftarTugas.dc.html` · 1440 × 900 |
| Peran | Guru |
| Tujuan | Melihat semua tugas dengan ringkasan pengumpulan, per topik |
| Kerangka | App shell + tab kelas (Tugas aktif) |

**Tata letak:** baris aksi → grup topik; tiap grup berjudul dengan garis bawah biru 2 px.

**Isi konten**

| Elemen | Teks |
|---|---|
| Aksi | **Buat** (terisi) · **Kalender** (outline) · filter **Semua topik ▾** (kanan) |
| Grup "Pergerakan Nasional" | **Esai: Dampak Sumpah Pemuda** — Tenggat 20 Des, 23.59 — Diserahkan **18** · Ditugaskan **4** · Dinilai **6**<br>**Kuis Mandiri Bab 3** — Tenggat 15 Des — **24** · **0** · **22** |
| Grup "Proklamasi" | **Peta Konsep Proklamasi** — Tenggat 22 Des — **7** · **17** · **0** |
| Grup "Tanpa topik" | **Presentasi Kelompok** — Dijadwalkan 24 Des — chip **Draf** — **0** · **0** · **0** |

**Interaksi dan state**

- Klik baris → Penilaian tugas tersebut. Menu opsi: Ubah, Duplikat, Hapus, Salin tautan.
- Tugas draf tampil dengan chip kuning dan tidak terlihat siswa.
- Filter topik menyaring grup; urutan grup dapat diubah dengan seret [Usulan].
- State kosong: "Belum ada tugas. Buat tugas pertama Anda." + tombol Buat [Usulan].

---

### 9.9 Komposer tugas

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Materi.dc.html` · 1440 × 1000 |
| Peran | Guru |
| Tujuan | Membuat dan mengubah tugas dalam satu layar |
| Kerangka | Layar penuh dengan bilah aksi sendiri (tanpa app shell) |

**Bilah aksi:** tombol tutup (×) · ikon tugas bulat biru · judul "Tugas" · chip netral **"Draf · tersimpan 09.12"** · ruang · **Pratinjau** (teks) · **Simpan draf** (outline) · **Tugaskan ▾** (tombol terbagi, terisi).

**Kolom kiri — formulir** (kartu putih radius 24 px, maks. 820 px)

- Field **Judul \*** = "Esai: Dampak Sumpah Pemuda" dengan penghitung "26/100".
- **Editor instruksi**: toolbar (Teks normal ▾, tebal, miring, daftar, tautan, unggah) dan isi:
  - "Tulis esai 600–800 kata tentang pengaruh Sumpah Pemuda terhadap persatuan nasional. Perhatikan hal berikut:"
  - Gunakan minimal dua sumber, salah satunya dari materi Bab 3.
  - Sertakan satu peristiwa yang mendukung argumenmu.
  - Serahkan dalam format DOCX atau PDF.
- **Lampiran**: tombol "Unggah berkas", "Tautan", "Dari materi kelas"; kartu lampiran:
  - *Bab 3 — Pergerakan Nasional.pdf* — PDF · 2,4 MB
  - *Rubrik Penilaian Esai.docx* — Dokumen · 120 KB
  - *Pidato Sumpah Pemuda* — youtube.com
  - *Panduan Sumber.pdf* — sedang diunggah (64%, batas putus-putus)

**Kolom kanan — setelan** (panel putih 340–400 px)

| Bagian | Isi |
|---|---|
| **Untuk** | Kelas = XI-A ▾ · Siswa = Semua siswa (24) ▾ |
| **Penilaian** | Poin = 100 · Tenggat = 20 Des 2026, 23.59 (ikon kalender) · Topik = Pergerakan Nasional ▾ |
| **Rubrik · 100 poin** | Argumen — 40 poin · Sumber — 30 poin · Bahasa — 30 poin (bilah proporsional) · tombol Edit |
| **Setelan** | Izinkan pengiriman terlambat (mati) · Pemeriksaan kemiripan — "Bandingkan dengan karya lain" (aktif) · Edit setelah diserahkan (mati) |

**Interaksi dan state**

- Simpan otomatis setiap perubahan; chip menampilkan "Draf · tersimpan HH.MM".
- **Tugaskan** memublikasikan tugas ke siswa terpilih dan membuat post Aliran. Panah pada tombol terbagi membuka opsi **Jadwalkan** (pilih tanggal dan jam) dan **Simpan sebagai draf**.
- Validasi sebelum menugaskan: judul terisi; total bobot rubrik sama dengan poin tugas; tenggat tidak di masa lalu.
- Lampiran: unggah dengan progres, tautan dengan pratinjau judul, atau pilih dari materi kelas. Hapus lampiran dengan ×.
- Tutup (×) dengan perubahan belum disimpan menampilkan konfirmasi [Usulan].
- Pemilihan siswa tertentu: dropdown "Siswa" membuka daftar dengan kotak centang [Usulan].

**Aturan bisnis**

- Jika "Izinkan pengiriman terlambat" mati, penyerahan setelah tenggat ditolak. Jika aktif, penyerahan ditandai **Terlambat**.
- "Edit setelah diserahkan" mati berarti penyerahan terkunci; siswa harus membatalkan penyerahan untuk mengedit [Usulan].

---

### 9.10 Penilaian — pekerjaan siswa

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Tugas.dc.html` · 1440 × 1010 |
| Peran | Guru |
| Tujuan | Menilai pekerjaan siswa dengan rubrik dan mengembalikannya |
| Kerangka | App shell + tab kelas (Tugas aktif) |

**Tata letak:** header → empat kartu statistik → tiga panel: **Daftar siswa** (kiri 280–320 px), **Dokumen** (tengah), **Panel nilai** (kanan 320–360 px).

**Header:** breadcrumb "Tugas › Esai: Dampak Sumpah Pemuda"; judul "Pekerjaan siswa"; chip biru **"Tenggat 20 Des, 23.59"**; tombol "Ekspor nilai".

**Kartu statistik**

| Kartu | Angka | Keterangan | Warna |
|---|---|---|---|
| Diserahkan | 18 | dari 24 siswa | `#D3E3FD` |
| Belum | 4 | perlu diingatkan | `#F9DEDC` |
| Terlambat | 2 | setelah 20 Des | `#FEEFC3` |
| Dinilai | 6 | dari 18 diserahkan | `#C4EED0` |

**Daftar siswa**

- Kolom pencarian "Cari siswa" (pil 48 px) dan tombol filter: **Semua 24** (aktif), Diserahkan 18, Belum 4.
- Baris (tinggi min. 60 px): avatar 36 px, nama, chip status, skor "nn/100" atau "—".

| Siswa | Status | Skor |
|---|---|---|
| Aisyah Putri | Dinilai | 92/100 |
| Bagas Pratama | Diserahkan | — |
| **Citra Lestari** (terpilih) | Diserahkan | — |
| Dimas Anggara | Terlambat | — |
| Eka Wulandari | Dinilai | 88/100 |
| Fajar Nugroho | Belum | — |
| Gita Maharani | Diserahkan | — |
| Hendra Saputra | Belum | — |
| Indah Permata | Diserahkan | — |

**Dokumen siswa**

- Header: ikon dokumen, "esai-sumpah-pemuda.docx", chip **Versi 3**, tombol unduh.
- Halaman: judul "Dampak Sumpah Pemuda terhadap Persatuan Nasional", penulis "Citra Lestari · XI-A".
- Paragraf: "Sumpah Pemuda 1928 menjadi titik temu berbagai organisasi kepemudaan yang sebelumnya bergerak sendiri-sendiri." Kalimat tersorot: "Ikrar satu tanah air, satu bangsa, dan satu bahasa memberi arah bersama."
- Komentar **Bu Ratna**: "Tambahkan sumber primer di sini."

**Panel nilai**

- Skor besar **84** / 100 + chip hijau "Tersimpan otomatis".
- Rubrik (tiga kriteria; tiap kriteria tiga level dalam kartu kecil):

| Kriteria | Maks. | Sangat baik | Baik | Cukup | Terpilih |
|---|---|---|---|---|---|
| Argumen | 40 poin | 40 | 30 | 20 | Sangat baik (40) |
| Sumber | 30 poin | 30 | 22 | 15 | Baik (22) |
| Bahasa | 30 poin | 30 | 22 | 15 | Baik (22) |

  Total: 40 + 22 + 22 = **84**.
- Field **Komentar pribadi**: "Argumenmu kuat. Perkuat bagian sumber dengan rujukan primer."
- Tombol: **Kembalikan** (terisi) · **Minta revisi** (outline).

**Interaksi dan state**

- Memilih level rubrik menghitung ulang skor total dan menyimpan otomatis.
- Memilih siswa di daftar memuat dokumen dan nilainya; panah atas/bawah berpindah siswa [Usulan].
- Komentar inline: pilih teks pada dokumen → tombol komentar → balon komentar muncul seperti pada desain.
- **Kembalikan**: nilai dan komentar terkirim ke siswa, status menjadi Dinilai, notifikasi dikirim. **Minta revisi**: status kembali ke Ditugaskan dengan catatan revisi, dan siswa dapat menyerahkan versi baru.
- Pekerjaan berstatus Belum tidak memiliki dokumen: tampilkan state kosong "Siswa belum menyerahkan" + tombol "Kirim pengingat" [Usulan].
- Filter Terlambat belum ada pada desain [Usulan: tambahkan chip "Terlambat 2"].

---

### 9.11 Orang

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Orang.dc.html` · 1440 × 1000 |
| Peran | Guru |
| Tujuan | Melihat dan mengelola guru dan siswa dalam kelas |
| Kerangka | App shell + tab kelas (Orang aktif) |

**Tata letak:** dua bagian berjudul dengan garis bawah biru 2 px: **Guru** dan **Siswa**.

**Isi konten**

| Elemen | Teks |
|---|---|
| Bagian Guru | Judul "Guru" (biru, 28 px) + tombol tambah (undang guru). Baris: avatar "R", **Bu Ratna**, "Pemilik kelas" |
| Bagian Siswa | Judul "Siswa" + teks "24 siswa" |
| Baris siswa | Kotak centang · avatar berwarna · nama · email (pola `nama.belakang@sekolah.id`) · menu opsi |
| Daftar contoh (10) | Aisyah Putri, Bagas Pratama, Citra Lestari, Dimas Anggara, Eka Wulandari, Fajar Nugroho, Gita Maharani, Hendra Saputra, Indah Permata, Joko Santoso |

**Interaksi dan state**

- Memilih satu atau lebih kotak centang menampilkan bilah aksi massal: Kirim email, Hapus dari kelas [Usulan].
- Menu opsi per siswa: Lihat nilai, Kirim email, Hapus dari kelas (dengan konfirmasi).
- Tombol undang guru dan siswa membuka dialog undangan dengan kode kelas dan tautan [Usulan].
- Daftar bertambah bertahap (24 siswa) dengan pencarian [Usulan].

---

### 9.12 Buku nilai

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Nilai.dc.html` · 1440 × 900 |
| Peran | Guru |
| Tujuan | Rekap nilai semua siswa untuk semua tugas |
| Kerangka | App shell + tab kelas (Nilai aktif) |

**Tata letak:** baris chip ringkasan + tombol ekspor → grid nilai di dalam kontainer gulir horizontal (lebar min. 820 px).

**Komponen UI**

- Chip ringkasan (tinggi 32 px): **Rata-rata kelas 82%** (biru) · **Tertinggi 92** (hijau) · **Perlu perhatian 3** (merah). Tombol "Ekspor nilai" (ikon unduh) rata kanan.
- Header kolom: nama tugas + "dari N" (poin maks.).
- Kolom: Siswa (240 px) · Esai Sumpah Pemuda (100) · Kuis Bab 3 (50) · Peta Konsep (100) · Presentasi (100) · Rata-rata (110 px).
- Sel kosong menampilkan chip merah **Belum**.

**Data contoh pada desain (10 siswa)**

| Siswa | Esai (100) | Kuis (50) | Peta (100) | Presentasi (100) | Rata-rata |
|---|---|---|---|---|---|
| Aisyah Putri | 92 | 48 | 88 | 90 | 90% |
| Bagas Pratama | Belum | 45 | 80 | Belum | 83% |
| Citra Lestari | 84 | 40 | 76 | 82 | 80% |
| Dimas Anggara | Belum | 38 | Belum | 70 | 72% |
| Eka Wulandari | 88 | 46 | 90 | 85 | 88% |
| Fajar Nugroho | Belum | Belum | Belum | Belum | — |
| Gita Maharani | 90 | 49 | 84 | 88 | 88% |
| Hendra Saputra | Belum | 30 | Belum | Belum | 60% |
| Indah Permata | 78 | 42 | 72 | 80 | 77% |
| Joko Santoso | 86 | 44 | 82 | Belum | 84% |

Rata-rata dari kolom Rata-rata siswa yang punya nilai: **80.7%** (chip pada desain menampilkan 82%; lihat Bagian 19).

**Rumus rata-rata siswa:** `jumlah skor yang sudah dinilai ÷ jumlah poin maksimum tugas yang sudah dinilai × 100`. Tugas yang belum dinilai (Belum) tidak dihitung ke pembagi. Siswa tanpa satu pun nilai menampilkan "—".

**Interaksi dan state**

- Klik sel nilai → membuka Penilaian untuk siswa dan tugas tersebut.
- Klik header tugas → membuka Penilaian tugas tersebut.
- "Ekspor nilai" menghasilkan berkas CSV/XLSX dengan kolom persis seperti grid [Usulan: format dipilih pada dialog].
- Kolom nama dibekukan saat gulir horizontal [Usulan].
- Definisi "Perlu perhatian" dan "Tertinggi" harus ditetapkan (Bagian 18).

---

### 9.13 Kalender

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Kalender.dc.html` · 1440 × 940 |
| Peran | Guru dan siswa |
| Tujuan | Melihat tenggat dan agenda semua kelas per bulan |
| Kerangka | App shell tanpa tab; navigasi aktif: Kalender |

**Komponen UI**

- Header: judul bulan **"Desember 2026"** · tombol sebelumnya/berikutnya · **Hari ini** · pemilih tampilan **Bulan** (aktif, tonal) / Minggu / Agenda.
- Grid 7 kolom, hari berurutan **Sen · Sel · Rab · Kam · Jum · Sab · Min** (Senin pertama), lima baris, sel min. 124 px. Hari di luar bulan berwarna sekunder.
- Hari ini (**13**) ditandai lingkaran biru 28 px dengan angka putih.
- Peristiwa tampil sebagai batang chip berwarna di dalam sel.

**Peristiwa contoh**

| Tanggal | Peristiwa | Warna |
|---|---|---|
| 10 Des | Slide Proklamasi | Biru |
| 15 Des | Kuis Bab 3 | Hijau |
| 17 Des | Rapat guru | Netral |
| 20 Des | Esai Sumpah Pemuda | Biru |
| 22 Des | Peta Konsep | Kuning |
| 24 Des | Presentasi Kelompok | Merah |

**Interaksi dan state**

- Klik peristiwa → detail tugas atau materi. Klik hari kosong → buat peristiwa (guru) [Usulan].
- Tampilan Minggu dan Agenda belum didesain [Usulan].
- Warna peristiwa mengikuti warna kelas [Usulan: saat ini memakai warna status].
- Peristiwa lebih dari tiga per hari diringkas "+N lagi" [Usulan].
- Desember 2026 dimulai pada hari Selasa, sehingga sel pertama adalah 30 November.

---

### 9.14 Setelan kelas

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `SetelanKelas.dc.html` · 1440 × 1300 |
| Peran | Guru (pemilik kelas) |
| Tujuan | Mengatur detail, akses, aliran, penilaian, dan menghapus atau mengarsipkan kelas |
| Kerangka | App shell + tab kelas (tidak ada tab yang aktif; dibuka dari ikon setelan) |

**Tata letak:** kolom tunggal maks. 760 px, lima kartu bertingkat.

| Kartu | Isi |
|---|---|
| **Detail kelas** | Field: Nama kelas = Sejarah Indonesia · Bagian = XI-A · Mata pelajaran = Sejarah · Ruang = Ruang 204 (grid 2 kolom) |
| **Umum** | Baris **Kode kelas** — x7k2m9q + tombol "Setel ulang" · Sakelar **Izinkan siswa bergabung** — "Kode kelas aktif" (aktif) · Sakelar **Tampilkan kelas yang diarsipkan** (mati) |
| **Aliran** | Baris **Siswa dapat** — "Memposting dan berkomentar" ▾ · Sakelar **Tampilkan tugas yang dihapus** (mati) |
| **Penilaian** | Baris **Sistem penilaian** — "Total poin" ▾ · Sakelar **Tampilkan nilai keseluruhan ke siswa** (aktif) |
| **Zona sensitif** | Judul merah. Tombol **Arsipkan kelas** (outline) · **Hapus kelas** (outline, teks `#B3261E`) |

**Interaksi dan state**

- Perubahan disimpan otomatis atau dengan tombol "Simpan" saat ada field berubah [Usulan: bilah simpan melayang].
- "Setel ulang" kode membatalkan kode lama; konfirmasi diperlukan.
- Opsi "Siswa dapat": Memposting dan berkomentar · Hanya berkomentar · Hanya guru yang memposting.
- "Arsipkan kelas" memindahkan kelas ke Arsip; "Hapus kelas" menghapus permanen dan memerlukan mengetik nama kelas sebagai konfirmasi.

---

### 9.15 Setelan akun (profil)

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Profil.dc.html` · 1440 × 1100 |
| Peran | Guru dan siswa |
| Tujuan | Mengelola profil, preferensi, notifikasi, dan keamanan |
| Kerangka | App shell tanpa tab; navigasi aktif: Setelan |

**Tata letak:** kolom kiri (kartu profil 260–300 px) + kolom kanan (tiga kartu setelan).

| Bagian | Isi |
|---|---|
| **Kartu profil** | Avatar 96 px "R" · **Ratna Dewi** · ratna@sekolah.id · chip biru "Guru" |
| **Preferensi** | Bahasa = Bahasa Indonesia ▾ · Zona waktu = WITA (UTC+8) ▾ |
| **Notifikasi** | Sakelar: **Tugas baru dan perubahan** — "Pemberitahuan email" (aktif) · **Pengingat tenggat** — "Satu hari sebelum tenggat" (aktif) · **Komentar pribadi** (aktif) · **Ringkasan mingguan** (mati) |
| **Keamanan** | **Kata sandi** — "Diubah 3 bulan lalu" + "Ubah" · **Verifikasi dua langkah** — "Melindungi akun Anda" + chip hijau "Aktif" · **Perangkat** — "2 perangkat masuk" + "Kelola" |

**Interaksi dan state**

- Perubahan notifikasi dan preferensi tersimpan seketika dengan snackbar "Perubahan disimpan" [Usulan].
- "Ubah" kata sandi membuka dialog (kata sandi lama, baru, konfirmasi) [Usulan]. "Kelola" perangkat menampilkan daftar sesi dan tombol "Keluar dari semua perangkat" [Usulan].
- Mengubah foto profil dengan mengklik avatar [Usulan].

---

### 9.16 Arsip (kelas diarsipkan)

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `Arsip.dc.html` · 1440 × 700 |
| Peran | Guru (dan siswa untuk kelas lamanya) |
| Tujuan | Melihat dan memulihkan kelas lama |
| Kerangka | App shell tanpa tab; navigasi aktif: Arsip |

**Isi konten**

- Judul: **Kelas diarsipkan**.
- Banner info (ikon arsip): "Kelas yang diarsipkan bersifat baca saja. Pulihkan untuk mengaktifkannya kembali."
- Tiga kartu kelas dengan header abu-abu `#747775`: **Sejarah Indonesia** — Kelas XI-A · Semester 2 2025 · **Sejarah Indonesia** — Kelas XI-B · Semester 2 2025 · **PKn** — Kelas XII · Semester 1 2025. Tiap kartu memiliki tombol teks **Pulihkan**.

**Interaksi dan state**

- Klik kartu → membuka kelas dalam mode baca saja (semua tombol penyuntingan nonaktif).
- "Pulihkan" memindahkan kelas kembali ke daftar aktif dan menampilkan snackbar dengan "Urungkan".
- State kosong: "Belum ada kelas yang diarsipkan." [Usulan].

---

### 9.17 Tugas saya (siswa)

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `SiswaTugas.dc.html` · 1440 × 860 |
| Peran | Siswa |
| Tujuan | Satu daftar tugas lintas kelas, dikelompokkan menurut tenggat |
| Kerangka | App shell mode siswa; navigasi aktif: Tugas saya |

**Komponen UI:** judul + sub-judul · tiga tombol filter · grup tugas dengan garis bawah biru · baris tugas: ikon bulat berwarna kelas, judul, nama kelas, tenggat dan chip status rata kanan.

**Isi konten**

| Elemen | Teks |
|---|---|
| Judul | Tugas saya — Semua kelas |
| Filter | **Ditugaskan 3** (aktif) · Terlambat 1 · Selesai 8 |
| Grup **Terlambat** | Laporan Praktikum Fotosintesis — Biologi — Tenggat 11 Des — chip merah *Terlambat* |
| Grup **Minggu ini** | Presentasi Kelompok — Bahasa Inggris — 24 Des — *Ditugaskan* · Esai: Dampak Sumpah Pemuda — Sejarah Indonesia — 20 Des — *Ditugaskan* · Peta Konsep Proklamasi — Sejarah Indonesia — 22 Des — chip kuning *Draf* |
| Grup **Selesai** | Kuis Mandiri Bab 3 — Sejarah Indonesia — Dinilai 44/50 — chip hijau *Dinilai* |

**Interaksi dan state**

- Klik baris → Detail tugas.
- Filter menyaring daftar. Lencana "Tugas saya" di navigasi = jumlah tugas Ditugaskan dan Terlambat.
- Pengelompokan: Terlambat → Minggu ini → Minggu depan → Nanti → Selesai, urut tenggat terdekat [Usulan: aturan tepat; lihat Bagian 19].
- Chip *Draf* berarti siswa sudah memulai tetapi belum menyerahkan.

---

### 9.18 Detail tugas (siswa)

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `SiswaDetail.dc.html` · 1440 × 960 |
| Peran | Siswa |
| Tujuan | Membaca instruksi, melihat lampiran, dan menyerahkan pekerjaan |
| Kerangka | App shell mode siswa; navigasi aktif: Tugas saya |

**Tata letak:** header tugas → dua kolom: **detail** (kiri) dan **Tugas Anda** (kanan, 340–400 px).

**Isi konten**

| Elemen | Teks |
|---|---|
| Header | Ikon tugas bulat biru · **Esai: Dampak Sumpah Pemuda** (biru, 32 px) · "Bu Ratna · 12 Des · 100 poin · Tenggat 20 Des, 23.59" · garis biru tipis |
| Instruksi | "Tulis esai 600–800 kata tentang pengaruh Sumpah Pemuda terhadap persatuan nasional. Sertakan minimal dua sumber dan rujuk materi Bab 3." |
| Lampiran | *Bab 3 — Pergerakan Nasional.pdf* (PDF · 2,4 MB) · *Rubrik Penilaian Esai.docx* (Dokumen · 120 KB) |
| Komentar kelas | Label "Komentar kelas" + kolom "Tambahkan komentar kelas" |
| Kartu **Tugas Anda** | Status hijau "Ditugaskan" · berkas *esai-sumpah-pemuda.docx* (184 KB) · tombol **Tambahkan atau buat** (outline, lebar penuh) · tombol **Serahkan** (terisi, lebar penuh) |
| Kartu **Komentar pribadi** | Tautan "Tambahkan komentar untuk Bu Ratna" |

**Interaksi dan state**

| Status | Tampilan kartu "Tugas Anda" |
|---|---|
| Ditugaskan | Seperti desain; "Serahkan" aktif bila ada berkas |
| Diserahkan | Status "Diserahkan"; tombol berubah menjadi "Batalkan penyerahan" (bila diizinkan) |
| Terlambat | Status merah "Terlambat"; "Serahkan" tetap aktif bila setelan terlambat diizinkan |
| Dinilai | Menampilkan nilai, rubrik per kriteria, dan komentar guru; tombol dinonaktifkan |

- "Tambahkan atau buat" membuka menu: Unggah berkas, Tautan, Buat dokumen [Usulan].
- Menyerahkan menampilkan dialog konfirmasi, lalu snackbar "Tugas diserahkan".
- Komentar pribadi hanya terlihat oleh siswa dan guru.

---

### 9.19 Nilai saya (siswa)

| Properti | Nilai |
|---|---|
| Berkas / ukuran | `SiswaNilai.dc.html` · 1440 × 860 |
| Peran | Siswa |
| Tujuan | Memantau nilai per mata pelajaran |
| Kerangka | App shell mode siswa; navigasi aktif: Nilai saya |

**Komponen UI:** judul + sub-judul · grid 3 kartu mata pelajaran (header berwarna kelas berisi nama dan persentase 40 px, badan berisi dua baris nilai terbaru).

**Isi konten**

| Kartu | Persentase | Baris |
|---|---|---|
| Sejarah Indonesia (`#0B57D0`) | **88%** | Kuis Mandiri Bab 3 — 44/50 · Peta Konsep — — |
| Biologi (`#146C2E`) | **81%** | Kuis Sel — 40/50 · Laporan Fotosintesis — Terlambat |
| Bahasa Inggris (`#8C4A00`) | **90%** | Esai Naratif — 90/100 · Presentasi Kelompok — — |

Judul halaman: **Nilai saya — Semester 1**.

**Interaksi dan state**

- Klik kartu → rincian nilai mata pelajaran (semua tugas, rubrik, komentar guru) [Usulan; belum didesain].
- Persentase memakai rumus buku nilai (Bagian 14.3). Mata pelajaran tanpa nilai menampilkan "—".
- Guru dapat menyembunyikan nilai keseluruhan melalui Setelan kelas; kartu menampilkan "Disembunyikan oleh guru".

---
