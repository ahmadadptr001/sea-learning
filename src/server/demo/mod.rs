mod documents;
use super::*;
use documents::sample;

pub fn enabled() -> bool {
    std::env::var("LUMINA_DEMO")
        .map(|s| s == "1")
        .unwrap_or(cfg!(debug_assertions))
}
const STUDENTS: [&str; 24] = [
    "Aisyah Putri",
    "Bagas Pratama",
    "Citra Lestari",
    "Dimas Anggara",
    "Eka Wulandari",
    "Fajar Nugroho",
    "Gita Maharani",
    "Hendra Saputra",
    "Indah Permata",
    "Joko Santoso",
    "Kartika Sari",
    "Laras Ayu",
    "Made Aditya",
    "Nina Oktavia",
    "Oki Setiawan",
    "Putra Utama",
    "Qori Amelia",
    "Rani Wijaya",
    "Salsa Nabila",
    "Taufik Hidayat",
    "Utami Putri",
    "Vina Lestari",
    "Wahyu Saputra",
    "Yuni Astuti",
];
const TITLE: &str = "Esai: Dampak Sumpah Pemuda";
const INSTRUCTIONS:&str="<p>Tulis esai 600–800 kata tentang pengaruh Sumpah Pemuda terhadap persatuan nasional. Perhatikan hal berikut:</p><ul><li>Gunakan minimal dua sumber, salah satunya dari materi Bab 3.</li><li>Sertakan satu peristiwa yang mendukung argumenmu.</li><li>Serahkan dalam format DOCX atau PDF.</li></ul>";
const QUOTE: &str =
    "Budi Utomo, yang berdiri pada 1908, dianggap tonggak pertama pergerakan nasional.";
const ESSAY_QUOTE: &str =
    "Ikrar satu tanah air, satu bangsa, dan satu bahasa memberi arah bersama.";

fn at(days: i64) -> i64 {
    (local(now(), 8)
        .date()
        .and_hms_opt(23, 59, 0)
        .unwrap()
        .and_utc()
        .timestamp()
        - 28800)
        + 86400 * days
}
fn user(con: &Connection, name: &str, login: &str, role: Role) -> Result<Id> {
    con.execute(
        "INSERT INTO users(name,login,role,demo,changed) VALUES(?,?,?,1,?)",
        params![name, login, format!("{role:?}"), at(-90)],
    )?;
    Ok(con.last_insert_rowid())
}
fn task(id: Id, author: Id, title: &str, due: i64, points: u32) -> Task {
    Task{id,author,title:title.into(),due:at(due),points,state:Visibility::Published,publish_at:at(-4),updated:at(-4),
        instructions:"<p>Baca kembali materi kelas. Susun jawaban dengan kata-katamu sendiri dan lampirkan hasil pekerjaanmu.</p>".into(),..Default::default()}
}
fn note(author: Id, file: &Attachment, page: usize, quote: &str, body: &str) -> Note {
    Note {
        file: file.key.clone(),
        page,
        quote: quote.into(),
        offset: None,
        comment: Comment {
            id: next_id(),
            author,
            body: body.into(),
            at: at(-2) - 53220,
        },
    }
}
fn completed(file: Attachment, when: Timestamp, score: Option<u32>) -> Work {
    Work {
        files: vec![file.clone()],
        versions: vec![Submission {
            files: vec![file],
            at: when,
        }],
        submitted: when,
        returned: score.is_some(),
        grade: Grade {
            score,
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn seed(con: &Connection, db: &Database) -> Result<()> {
    let ratna = user(con, "Ratna Dewi", "ratna@sekolah.id", Role::Guru)?;
    let dimas = user(con, "Pak Dimas", "dimas@sekolah.id", Role::Guru)?;
    let sari = user(con, "Bu Sari", "sari@sekolah.id", Role::Guru)?;
    let mut students = Vec::new();
    for name in STUDENTS {
        let login = if name == "Rani Wijaya" {
            "rani@sekolah.id".to_owned()
        } else {
            format!("{}@sekolah.id", name.to_lowercase().replace(' ', "."))
        };
        students.push(user(con, name, &login, Role::Siswa)?);
    }
    let rani = students[17];
    let mut main_class = 0;
    for (index, (owner, subject, section, code, color, semester)) in [
        (ratna, "Sejarah", "XI-A", "x7k2m9q", 0, "Semester 1"),
        (ratna, "Sejarah", "XI-B", "s4b8n2w", 1, "Semester 1"),
        (ratna, "Sejarah", "X-C", "k5c9g7n", 2, "Semester 1"),
        (ratna, "PKn", "XII", "p3n6d4f", 3, "Semester 1"),
        (dimas, "Biologi", "XI-A", "bio49wa", 1, "Semester 1"),
        (sari, "Bahasa Inggris", "XI-A", "eng58yu", 2, "Semester 1"),
        (ratna, "Sejarah", "XI-A", "lama412", 0, "Semester 2 2025"),
        (ratna, "Sejarah", "XI-B", "lama413", 1, "Semester 2 2025"),
        (ratna, "PKn", "XII", "lama615", 3, "Semester 1 2025"),
    ]
    .into_iter()
    .enumerate()
    {
        let name = if subject == "Sejarah" {
            "Sejarah Indonesia"
        } else {
            subject
        };
        let info = Settings {
            name: name.into(),
            section: section.into(),
            subject: subject.into(),
            room: "Ruang 204".into(),
            semester: semester.into(),
            ..Default::default()
        };
        let id = db::create(con, owner, &info, color, code, index >= 6)?;
        if index == 0 {
            main_class = id;
        }
        let roster: Vec<Id> = match index {
            0 => students.clone(),
            1..=3 => students.iter().copied().filter(|p| *p != rani).collect(),
            4..=6 => vec![rani],
            _ => vec![],
        };
        for p in &roster {
            con.execute("INSERT INTO members VALUES(?,?)", [id, *p])?;
        }
        let mut class = db::load(con, id, None)?;
        match index {
            0 => history(con, db, &mut class, &students)?,
            1..=3 => {
                let (name, days, n) = [
                    ("Laporan Fotosintesis", 4, 5),
                    ("Kuis Mandiri Bab 3", 1, 3),
                    ("Diskusi Pancasila", 7, 0),
                ][index - 1];
                let mut t = task(1, owner, name, days, 100);
                for &p in roster.iter().take(n) {
                    let f = sample(
                        con,
                        db,
                        id,
                        p,
                        "jawaban.docx",
                        vec![format!(
                            "{name}\n\nCatatan hasil diskusi kelompok dan simpulan pengamatan."
                        )],
                        at(-1),
                    )?;
                    t.works.insert(p, completed(f, at(-1), None));
                }
                class.tasks.push(t);
            }
            4 | 5 => {
                let biology = index == 4;
                let mut t = if biology {
                    task(1, owner, "Laporan Praktikum Fotosintesis", -3, 100)
                } else {
                    task(1, owner, "Presentasi Kelompok", 10, 100)
                };
                t.late = biology;
                class.tasks.push(t);
                let previous = if biology {
                    vec![
                        ("Kuis Sel", 40, 50),
                        ("Struktur Sel", 82, 100),
                        ("Jaringan Tumbuhan", 81, 100),
                    ]
                } else {
                    vec![
                        ("Esai Naratif", 90, 100),
                        ("Latihan Percakapan", 45, 50),
                        ("Reading Log", 90, 100),
                        ("Deskripsi Tempat", 45, 50),
                    ]
                };
                for (i, (title, score, max)) in previous.into_iter().enumerate() {
                    let mut t = task(2 + i as Id, owner, title, -6 - i as i64, max);
                    t.publish_at = at(-15 - i as i64);
                    let f=sample(con,db,id,rani,"pekerjaan.docx",vec![format!("{title}\nRani Wijaya\n\nHasil latihan mandiri dan catatan dari materi kelas.")],t.due-3600)?;
                    let mut w = completed(f, t.due - 3600, Some(score));
                    w.grade.feedback = "Kerja bagus. Pertahankan ketelitianmu.".into();
                    t.works.insert(rani, w);
                    class.tasks.push(t);
                }
            }
            _ => {
                class.posts.push(Post {
                    id: 1,
                    content: Comment {
                        id: next_id(),
                        author: owner,
                        body:
                            "Selamat berlibur. Terima kasih atas kerja keras kalian semester ini."
                                .into(),
                        at: at(-310),
                    },
                    ..Default::default()
                });
            }
        }
        db::save(con, &class)?;
    }
    for (target, labels) in [
        (
            ratna,
            [
                "Citra Lestari menyerahkan esai",
                "Bagas Pratama menyerahkan esai",
                "Materi Bab 3 telah dibuka oleh 21 siswa",
            ],
        ),
        (
            rani,
            [
                "Tugas baru · Esai: Dampak Sumpah Pemuda",
                "Materi Bab 3 sudah terbit",
                "Nilai Kuis Mandiri Bab 3 telah dikembalikan",
            ],
        ),
    ] {
        for (i, title) in labels.into_iter().enumerate() {
            let href = match (target == ratna, i) {
                (true, 0) => format!("/dashboard/kelas/{main_class}/tugas/1/{}", students[2]),
                (true, 1) => format!("/dashboard/kelas/{main_class}/tugas/1/{}", students[1]),
                (false, 0) => format!("/dashboard/tugas/{main_class}/1"),
                (false, 2) => format!("/dashboard/tugas/{main_class}/2"),
                _ => format!("/dashboard/kelas/{main_class}/materi/1"),
            };
            notifications::notify(
                con,
                target,
                Some(main_class),
                title,
                &href,
                notifications::Category::Update,
                None,
            )?;
        }
    }
    Ok(())
}

fn history(con: &Connection, db: &Database, c: &mut Class, students: &[Id]) -> Result<()> {
    let author = c.owner;
    let id = c.id;
    let rani = students[17];
    c.topics = ["Pergerakan Nasional", "Proklamasi", "Orde Baru"]
        .into_iter()
        .enumerate()
        .map(|(i, n)| Topic {
            id: i as Id + 1,
            name: n.into(),
        })
        .collect();
    let chapter=vec![
        "BAB 3\nPergerakan Nasional\n\nSejarah Indonesia · Kelas XI-A".to_string(),
        "Tujuan pembelajaran\n\nBuat garis waktu pergerakan dan jelaskan perkembangan gagasan persatuan.".into(),
        format!("BAB 3\nPergerakan Nasional\n\nAwal abad ke-20 menandai lahirnya kesadaran baru di kalangan terpelajar bumiputra. Organisasi modern mulai menggantikan perlawanan bersenjata.\n\n{QUOTE}\n\nApa yang berubah ketika gagasan tentang persatuan dibicarakan di ruang belajar dan organisasi pemuda? Tandai dua kata kunci dalam bacaan ini.\n\nTuliskan pendapatmu dan bandingkan dengan hasil diskusi kelompok."),
        "Membaca sumber\n\nSiapa penulisnya? Kapan naskah itu dibuat? Catat petunjuk yang dapat kamu temukan.".into(),
        "Organisasi pemuda\n\nPilih satu organisasi dalam materi dan susun pertanyaan untuk diskusi kelas.".into(),
        "Garis waktu\n\nLetakkan setiap peristiwa pada garis waktu, lalu beri keterangan singkat.".into(),
        "Bahasa persatuan\n\nBaca ikrar Sumpah Pemuda. Apa yang dimaksud dengan menjunjung bahasa persatuan?".into(),
        "Diskusi kelompok\n\nSampaikan pendapatmu dengan satu alasan dan satu contoh dari bacaan.".into(),
        "Latihan sumber\n\nBandingkan dua tulisan yang memuat peristiwa yang sama. Bagaimana sudut pandang keduanya?".into(),
        "Peta konsep\n\nHubungkan gagasan, tokoh, dan organisasi dengan menggunakan kata kerja.".into(),
        "Refleksi\n\nApa makna persatuan di lingkungan sekolahmu?".into(),
        "Tugas akhir\n\nGunakan dua sumber untuk menyusun esai dan cantumkan rujukan lengkap.".into(),
    ];
    use Visibility::*;
    for (index, (title, ext, topic, state, days)) in [
        ("Bab 3 — Pergerakan Nasional", "pdf", 1, Published, -3),
        ("Slide Kebangkitan Nasional", "pptx", 1, Published, -6),
        ("Pidato Sumpah Pemuda", "mp4", 1, Published, -8),
        ("Catatan Bacaan", "docx", 1, Draft, -1),
        ("Naskah Proklamasi", "pdf", 2, Published, -9),
        ("Wawancara Saksi Sejarah", "mp4", 2, Scheduled, 3),
        ("Lembar Kerja", "docx", 2, Draft, -1),
        ("Slide Pengantar", "pptx", 3, Draft, -1),
        ("Daftar Bacaan", "pdf", 3, Draft, -1),
    ]
    .into_iter()
    .enumerate()
    {
        let pages=match ext {
            "mp4"=>vec![],
            "pptx"=>vec![format!("{title}\n\nSejarah Indonesia · Kelas XI-A"),"Diskusi\n\nBagaimana peran organisasi dalam membangun persatuan?".into(),"Latihan\n\nSusun garis waktu singkat dari sumber bacaanmu.".into()],
            _ if index==0=>chapter.clone(),
            _ if index==3=>vec![format!("{title}\nSejarah Indonesia · XI-A\n\nTuliskan gagasan utama yang kamu temukan dalam bacaan. Jelaskan peran organisasi pemuda dengan satu contoh dari teks.\n\n1. Apa yang mendorong lahirnya organisasi pemuda?\n\n2. Bagaimana perbedaan latar belakang para anggota memengaruhi diskusi mereka?\n\n3. Pilih satu kutipan yang menurutmu paling penting. Tuliskan alasannya dan cantumkan sumbernya.\n\nBandingkan jawabanmu dengan seorang teman sebelum diskusi kelas.")],
            _=>vec![format!("{title}\n\nTuliskan gagasan utama yang kamu temukan, lalu berikan contoh dan rujukan yang mendukungnya.")],
        };
        let name = format!("{title}.{ext}");
        let file = sample(con, db, id, author, &name, pages, at(days.min(-1)))?;
        let mut m = Material {
            id: index as Id + 1,
            title: title.into(),
            topic,
            author,
            state,
            publish_at: at(days),
            download: true,
            ..Default::default()
        };
        if index == 0 {
            for d in [-12, -8] {
                m.files.push(sample(
                    con,
                    db,
                    id,
                    author,
                    &name,
                    chapter[..if d == -12 { 4 } else { 8 }].to_vec(),
                    at(d),
                )?);
            }
            m.notes.push(note(
                author,
                &file,
                2,
                QUOTE,
                "Tekankan peran Budi Utomo sebagai titik awal.",
            ));
            for p in students.iter().take(22).filter(|p| **p != rani) {
                m.opens.insert(*p, at(-1));
            }
        }
        m.files.push(file);
        c.materials.push(m);
    }
    let chapter = c.materials[0].file().clone();
    c.posts.push(Post {
        id: 1,
        content: Comment {
            id: next_id(),
            author,
            at: at(-2),
            body:
                "Selamat pagi. Materi Bab 3 sudah terbit. Silakan baca sebelum pertemuan hari Rabu."
                    .into(),
        },
        files: vec![chapter.clone()],
        ..Default::default()
    });
    let mut essay = task(1, author, TITLE, 6, 100);
    essay.topic = 1;
    essay.instructions = INSTRUCTIONS.into();
    essay.similarity = true;
    essay.rubric = [("Argumen", 40), ("Sumber", 30), ("Bahasa", 30)]
        .into_iter()
        .map(|(n, max)| Criterion {
            name: n.into(),
            max,
        })
        .collect();
    essay.files = vec![
        chapter,
        sample(
            con,
            db,
            id,
            author,
            "Rubrik Penilaian Esai.docx",
            vec![
                "Rubrik Penilaian Esai\n\nArgumen · 40 poin\nSumber · 30 poin\nBahasa · 30 poin"
                    .into(),
            ],
            at(-4),
        )?,
    ];
    let mut quiz = task(2, author, "Kuis Mandiri Bab 3", 1, 50);
    quiz.topic = 1;
    quiz.publish_at = at(-9);
    let mut map = task(3, author, "Peta Konsep Proklamasi", 8, 100);
    map.topic = 2;
    map.publish_at = at(-10);
    let mut presentation = task(4, author, "Presentasi Kelompok", 10, 100);
    presentation.state = Draft;
    presentation.publish_at = 0;
    for (i, &p) in students.iter().enumerate() {
        if ![5, 7, 17, 22].contains(&i) || p == rani {
            let body=format!("Dampak Sumpah Pemuda terhadap Persatuan Nasional\n{} · XI-A\n\nSumpah Pemuda 1928 menjadi titik temu berbagai organisasi kepemudaan yang sebelumnya bergerak sendiri-sendiri. {ESSAY_QUOTE}\n\nGagasan persatuan itu dapat dipahami melalui pilihan kata dalam ikrar. Ketiga bagian saling melengkapi dan menjelaskan hubungan antara tanah air, bangsa, dan bahasa.\n\nDi sekolah, arti persatuan tampak saat teman dari berbagai daerah bekerja sama. Perbedaan bahasa sehari-hari memperkaya percakapan kita.",STUDENTS[i]);
            let f = sample(
                con,
                db,
                id,
                p,
                "esai-sumpah-pemuda.docx",
                vec![body],
                at(-1),
            )?;
            let score = match i {
                0 | 6 => Some(92),
                4 | 9 => Some(85),
                10 | 14 => Some(84),
                _ => None,
            };
            let mut w = if p == rani {
                Work {
                    files: vec![f.clone()],
                    ..Default::default()
                }
            } else {
                completed(f.clone(), at(-1), score)
            };
            w.late = i == 3 || i == 13;
            if let Some(n) = score {
                w.grade.levels = match n {
                    92 => vec![Some(40), Some(30), Some(22)],
                    85 => vec![Some(40), Some(30), Some(15)],
                    _ => vec![Some(40), Some(22), Some(22)],
                };
            }
            if i == 2 {
                for version in 1..=2 {
                    let previous = sample(
                        con,
                        db,
                        id,
                        p,
                        &f.name,
                        vec![format!(
                            "Dampak Sumpah Pemuda\nCitra Lestari · Draf {version}\n\n{ESSAY_QUOTE}"
                        )],
                        at(-4 + version),
                    )?;
                    w.versions.insert(
                        version as usize - 1,
                        Submission {
                            files: vec![previous],
                            at: at(-4 + version),
                        },
                    );
                }
                w.grade = Grade {
                    score: Some(84),
                    feedback_author: author,
                    revision_message: 0,
                    levels: vec![Some(40), Some(22), Some(22)],
                    feedback: "Argumenmu kuat. Perkuat bagian sumber dengan rujukan primer.".into(),
                    notes: vec![note(
                        author,
                        &f,
                        0,
                        ESSAY_QUOTE,
                        "Tambahkan sumber primer di sini.",
                    )],
                };
            }
            essay.works.insert(p, w);
        }
        let score = if i == 5 || i == 7 {
            None
        } else {
            Some([48, 45, 40, 38, 46, 42, 49, 30, 42, 44][i % 10])
        };
        let f = sample(
            con,
            db,
            id,
            p,
            "kuis-bab-3.txt",
            vec![format!(
                "Kuis Mandiri Bab 3\n{}\n\nJawaban dan rangkuman bacaan tentang organisasi pemuda.",
                STUDENTS[i]
            )],
            at(-3),
        )?;
        let mut w = completed(f, at(-3), if p == rani { Some(44) } else { score });
        if p == rani {
            w.grade.feedback = "Bagus. Lengkapi jawaban nomor tiga dengan contoh.".into();
        }
        quiz.works.insert(p, w);
        if i < 7 || p == rani {
            let f = sample(
                con,
                db,
                id,
                p,
                "peta-konsep.docx",
                vec![format!(
                    "Peta Konsep Proklamasi\n{}\n\nTokoh · Peristiwa · Dampak",
                    STUDENTS[i]
                )],
                at(-1),
            )?;
            map.works.insert(
                p,
                if p == rani {
                    Work {
                        files: vec![f],
                        ..Default::default()
                    }
                } else {
                    completed(f, at(-1), None)
                },
            );
        }
    }
    c.tasks = vec![essay, quiz, map, presentation];
    c.events = vec![
        Event {
            id: 1,
            author: c.owner,
            title: "Rapat guru".into(),
            at: at(3) - 36000,
            teachers_only: true,
            ..Default::default()
        },
        Event {
            id: 2,
            author: c.owner,
            title: "Slide Proklamasi".into(),
            at: at(-4) - 36000,
            teachers_only: false,
            ..Default::default()
        },
    ];
    Ok(())
}
