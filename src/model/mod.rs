//! Data shared by the server and the hydrated Leptos views.
//! Credentials, session keys, mail jobs and private storage paths never enter this model.
mod commands;
mod time;

pub use commands::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub use time::*;

pub type Id = i64;
pub type Timestamp = i64;
pub const MAX_FILE_BYTES: u64 = 100 * 1024 * 1024;
pub const MAX_ANSWER_BYTES: u64 = 10 * 1024 * 1024;
pub const FILE_TYPES: &str =
    ".pdf,.doc,.docx,.ppt,.pptx,.mp4,.webm,.png,.jpg,.jpeg,.txt,.csv,.xls,.xlsx,.mp3,.webp";
pub const COLORS: [&str; 8] = [
    "#0b57d0", "#146c2e", "#8c4a00", "#00696b", "#b3261e", "#7036aa", "#37469a", "#a22364",
];
pub const THEME_NAMES: [&str; COLORS.len()] = [
    "Biru",
    "Hijau",
    "Jingga",
    "Toska",
    "Merah",
    "Ungu",
    "Nila",
    "Merah muda",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Role {
    #[default]
    Guru,
    Siswa,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Person {
    pub id: Id,
    pub name: String,
    pub login: String,
    pub role: Role,
    pub photo: String,
    pub demo: bool,
}
impl Person {
    pub fn profile(&self) -> String {
        format!("/dashboard/profil/{}", self.id)
    }
    pub fn teacher(&self) -> bool {
        self.role == Role::Guru
    }
    pub fn cursor_name(&self) -> String {
        self.name.split_whitespace().next().unwrap_or("Saya").into()
    }
    pub fn display(&self) -> &str {
        if self.demo && self.name == "Ratna Dewi" {
            "Bu Ratna"
        } else {
            &self.name
        }
    }
}

/// The public layout only needs the theme and a short label for this visitor.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PublicTheme {
    #[default]
    System,
    Guest(bool),
    Member {
        dark: bool,
        name: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub zone: i32,
    pub updates: bool,
    pub reminders: bool,
    pub private: bool,
    pub weekly: bool,
    pub dark: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sidebar_order: Vec<Id>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            zone: 8,
            updates: true,
            reminders: true,
            private: true,
            weekly: false,
            dark: false,
            sidebar_order: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: Id,
    pub agent: String,
    pub since: Timestamp,
    pub expires: Timestamp,
    pub current: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub id: Id,
    pub title: String,
    pub href: String,
    pub time: Timestamp,
    pub read: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Workspace {
    pub revision: String,
    pub public_origin: Option<String>,
    pub me: Person,
    pub prefs: Preferences,
    pub now: Timestamp,
    pub changed: Timestamp,
    pub mfa: bool,
    pub mail_enabled: bool,
    pub devices: Vec<Device>,
    pub notices: Vec<Notice>,
    pub classes: Vec<Class>,
}

#[derive(Serialize, Deserialize, Clone)]
pub enum WorkspaceUpdate {
    SignedOut,
    Current,
    Changed(Box<Workspace>),
}

impl Workspace {
    pub fn active(&self) -> impl Iterator<Item = &Class> {
        self.classes.iter().filter(|c| !c.archived)
    }
    pub fn class(&self, id: Id) -> Option<&Class> {
        self.classes.iter().find(|c| c.id == id)
    }
    pub fn tasks(&self) -> impl Iterator<Item = (&Class, &Task)> {
        self.active()
            .flat_map(|c| c.tasks.iter().filter(|t| t.live()).map(move |t| (c, t)))
    }
    pub fn pending(&self) -> usize {
        if self.me.teacher() {
            self.tasks().map(|(_, t)| t.stats().pending()).sum()
        } else {
            self.tasks()
                .filter(|(_, t)| !t.work(self.me.id).handed_in())
                .count()
        }
    }
    pub fn person(&self, id: Id) -> Person {
        if self.me.id == id {
            return self.me.clone();
        }
        self.classes
            .iter()
            .find_map(|c| c.people.iter().find(|p| p.id == id))
            .cloned()
            .unwrap_or_else(|| Person {
                name: "Mantan anggota".into(),
                ..Default::default()
            })
    }
    pub fn label_date(&self, t: Timestamp) -> String {
        date(t, self.prefs.zone)
    }
    pub fn label_time(&self, t: Timestamp) -> String {
        time(t, self.prefs.zone)
    }
    pub fn deadline(&self, t: Timestamp) -> String {
        if t == 0 {
            "Tanpa tenggat".to_string()
        } else {
            format!("Tenggat {}, {}", self.label_date(t), self.label_time(t))
        }
    }
    pub fn task_href(&self, c: &Class, t: &Task) -> String {
        if self.me.teacher() {
            if t.live() {
                c.href(&format!("tugas/{}", t.id))
            } else {
                c.href(&format!("tugas/{}/ubah", t.id))
            }
        } else {
            format!("/dashboard/tugas/{}/{}", c.id, t.id)
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StreamRule {
    #[default]
    Everyone,
    Comment,
    Teacher,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<usize>,
    pub name: String,
    pub section: String,
    pub subject: String,
    pub room: String,
    pub semester: String,
    pub join: bool,
    pub show_archive: bool,
    pub allow: StreamRule,
    pub show_deleted: bool,
    pub show_grade: bool,
    pub equal_weight: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: None,
            name: String::new(),
            section: String::new(),
            subject: String::new(),
            room: String::new(),
            semester: "Semester 1".into(),
            join: true,
            show_archive: false,
            allow: StreamRule::Everyone,
            show_deleted: false,
            show_grade: true,
            equal_weight: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Class {
    pub id: Id,
    pub owner: Id,
    pub code: String,
    pub color: usize,
    pub info: Settings,
    pub archived: bool,
    pub people: Vec<Person>,
    pub topics: Vec<Topic>,
    pub materials: Vec<Material>,
    pub tasks: Vec<Task>,
    /// The current teacher's unpublished changes to already assigned tasks.
    pub edits: BTreeMap<Id, Task>,
    pub posts: Vec<Post>,
    pub events: Vec<Event>,
}

impl Class {
    pub fn href(&self, page: &str) -> String {
        if page.is_empty() || page == "aliran" {
            format!("/dashboard/kelas/{}", self.id)
        } else {
            format!("/dashboard/kelas/{}/{page}", self.id)
        }
    }
    pub fn color(&self) -> &'static str {
        COLORS[self.color % COLORS.len()]
    }
    pub fn title(&self, short: bool) -> String {
        let name = if short && !self.info.subject.is_empty() {
            &self.info.subject
        } else {
            &self.info.name
        };
        if self.info.section.is_empty() {
            name.clone()
        } else {
            format!("{name} · {}", self.info.section)
        }
    }
    pub fn section(&self) -> String {
        if self.info.section.is_empty() {
            self.info.subject.clone()
        } else {
            format!("Kelas {}", self.info.section)
        }
    }
    pub fn students(&self) -> impl Iterator<Item = &Person> {
        self.people.iter().filter(|p| !p.teacher())
    }
    pub fn teachers(&self) -> impl Iterator<Item = &Person> {
        self.people.iter().filter(|p| p.teacher())
    }
    pub fn topic(&self, id: Id) -> &str {
        self.topics
            .iter()
            .find(|t| t.id == id)
            .map_or("Tanpa topik", |t| t.name.as_str())
    }
    pub fn material(&self, id: Id) -> Option<&Material> {
        self.materials.iter().find(|m| m.id == id)
    }
    pub fn task(&self, id: Id) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id && !t.deleted)
    }
    pub fn grades(&self) -> impl Iterator<Item = &Task> {
        self.tasks.iter().filter(|t| t.live())
    }
    pub fn average(&self, student: Id) -> Option<f64> {
        let mut scored = 0.0;
        let mut maximum = 0.0;
        for t in self.grades().filter(|t| t.assigned(student)) {
            if let Some(score) = t.work(student).returned_score() {
                if self.info.equal_weight {
                    scored += score as f64 / t.points.max(1) as f64;
                    maximum += 1.0;
                } else {
                    scored += score as f64;
                    maximum += t.points as f64;
                }
            }
        }
        (maximum > 0.0).then(|| scored * 100.0 / maximum)
    }
    pub fn can_post(&self, p: &Person) -> bool {
        !self.archived && (p.teacher() || self.info.allow == StreamRule::Everyone)
    }
    pub fn can_comment(&self, p: &Person) -> bool {
        !self.archived && (p.teacher() || self.info.allow != StreamRule::Teacher)
    }
}

pub fn percent(p: Option<f64>) -> String {
    p.map(|x| format!("{}%", x.round()))
        .unwrap_or_else(|| "—".into())
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Topic {
    pub id: Id,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Visibility {
    #[default]
    Draft,
    Scheduled,
    Published,
}
impl Visibility {
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Draf",
            Self::Scheduled => "Terjadwal",
            Self::Published => "Terbit",
        }
    }
    pub fn tone(self) -> &'static str {
        match self {
            Self::Draft => "warn",
            Self::Scheduled => "info",
            Self::Published => "success",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Attachment {
    pub key: String,
    pub name: String,
    pub size: u64,
    pub url: String,
    pub uploaded: Timestamp,
}
impl Attachment {
    pub fn ext(&self) -> String {
        if !self.url.is_empty() {
            return "link".into();
        }
        self.name
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default()
    }
    pub fn office(&self) -> bool {
        matches!(
            self.ext().as_str(),
            "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx"
        )
    }
    pub fn source_code(&self) -> bool {
        matches!(
            self.ext().as_str(),
            "py" | "pyw"
                | "rs"
                | "js"
                | "mjs"
                | "cjs"
                | "ts"
                | "tsx"
                | "jsx"
                | "java"
                | "c"
                | "cc"
                | "h"
                | "hpp"
                | "cpp"
                | "go"
                | "rb"
                | "php"
                | "swift"
                | "kt"
                | "kts"
                | "cs"
                | "html"
                | "htm"
                | "css"
                | "scss"
                | "sass"
                | "vue"
                | "svelte"
                | "dart"
                | "lua"
                | "r"
                | "jl"
                | "scala"
                | "xml"
                | "json"
                | "toml"
                | "yaml"
                | "yml"
                | "sql"
                | "md"
                | "sh"
                | "bash"
                | "ps1"
                | "bat"
                | "cmd"
                | "zig"
                | "asm"
        ) || matches!(self.name.as_str(), "Dockerfile" | "Makefile")
    }
    pub fn href(&self) -> String {
        if !self.url.is_empty() {
            self.url.clone()
        } else {
            format!("/berkas/{}", self.key)
        }
    }
    pub fn download(&self) -> String {
        format!("/berkas/{}?unduh=1", self.key)
    }
    pub fn size(&self) -> String {
        if self.size >= 1_048_576 {
            format!("{:.1} MB", self.size as f64 / 1_048_576.0).replace('.', ",")
        } else if self.size >= 1024 {
            format!("{} KB", self.size.div_ceil(1024))
        } else {
            format!("{} B", self.size)
        }
    }
    pub fn label(&self) -> String {
        if !self.url.is_empty() {
            return url::Url::parse(&self.url)
                .ok()
                .and_then(|u| u.host_str().map(str::to_owned))
                .unwrap_or_else(|| "Tautan".into());
        }
        let ext = self.ext();
        let typ = match ext.as_str() {
            "doc" | "docx" | "txt" => "Dokumen".into(),
            "xls" | "xlsx" => "Lembar kerja".into(),
            "ppt" | "pptx" => "Slide".into(),
            "mp4" | "webm" => "Video".into(),
            "zip" => "Arsip ZIP".into(),
            "py" => "Python".into(),
            "rs" => "Rust".into(),
            "" => "Berkas".into(),
            _ => ext.to_uppercase(),
        };
        format!("{typ} · {}", self.size())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Material {
    pub id: Id,
    pub title: String,
    pub topic: Id,
    pub author: Id,
    pub files: Vec<Attachment>,
    pub state: Visibility,
    pub publish_at: Timestamp,
    /// Moving a live lesson on the calendar never revokes existing access
    /// or rewrites the original publication history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub calendar_order: Vec<u8>,
    pub download: bool,
    pub opens: BTreeMap<Id, Timestamp>,
    pub notes: Vec<Note>,
    pub deleted_at: Timestamp,
}
impl Material {
    pub fn agenda_time(&self) -> Option<Timestamp> {
        match self.state {
            Visibility::Scheduled if self.deleted_at == 0 => Some(self.publish_at),
            Visibility::Published if self.live() && self.publish_at != 0 => {
                Some(self.calendar_at.unwrap_or(self.publish_at))
            }
            _ => None,
        }
    }
    pub fn live(&self) -> bool {
        self.state == Visibility::Published && self.deleted_at == 0
    }
    pub fn file(&self) -> &Attachment {
        self.files.last().expect("materi harus memiliki berkas")
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Criterion {
    pub name: String,
    pub max: u32,
}
impl Criterion {
    pub fn levels(&self) -> [u32; 3] {
        [self.max, self.max.saturating_mul(3) / 4, self.max / 2]
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Task {
    pub id: Id,
    pub title: String,
    pub author: Id,
    pub instructions: String,
    pub files: Vec<Attachment>,
    pub topic: Id,
    pub points: u32,
    pub due: Timestamp,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub calendar_order: Vec<u8>,
    pub state: Visibility,
    pub publish_at: Timestamp,
    pub updated: Timestamp,
    pub targets: Vec<Id>,
    pub rubric: Vec<Criterion>,
    pub late: bool,
    pub edit: bool,
    pub similarity: bool,
    pub deleted: bool,
    pub works: BTreeMap<Id, Work>,
    pub comments: Vec<Comment>,
}

impl Task {
    pub fn live(&self) -> bool {
        self.state == Visibility::Published && !self.deleted
    }
    pub fn assigned(&self, id: Id) -> bool {
        self.targets.is_empty() || self.targets.contains(&id)
    }
    pub fn work(&self, id: Id) -> &Work {
        static EMPTY: std::sync::LazyLock<Work> = std::sync::LazyLock::new(Work::default);
        self.works.get(&id).unwrap_or(&EMPTY)
    }
    pub fn overdue(&self, now: Timestamp) -> bool {
        self.due != 0 && now > self.due
    }
    pub fn stats(&self) -> Stats {
        let mut counts = Stats::default();
        for work in self.works.values().filter(|w| w.handed_in()) {
            if work.late {
                counts.late += 1
            } else {
                counts.on_time += 1
            }
            if work.returned {
                counts.graded += 1
            }
        }
        counts
    }
    pub fn total(&self, c: &Class) -> usize {
        if self.live() {
            c.students().filter(|p| self.assigned(p.id)).count()
        } else {
            0
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Stats {
    pub on_time: usize,
    pub late: usize,
    pub graded: usize,
}
impl Stats {
    pub fn submitted(self) -> usize {
        self.on_time + self.late
    }
    pub fn pending(self) -> usize {
        self.submitted().saturating_sub(self.graded)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Submission {
    pub files: Vec<Attachment>,
    pub at: Timestamp,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Work {
    pub files: Vec<Attachment>,
    pub versions: Vec<Submission>,
    pub submitted: Timestamp,
    pub late: bool,
    pub returned: bool,
    pub revision: bool,
    pub grade: Grade,
    pub messages: Vec<Comment>,
    pub similarity: Option<u8>,
}
impl Work {
    pub fn handed_in(&self) -> bool {
        self.submitted > 0
    }
    pub fn returned_score(&self) -> Option<u32> {
        self.grade.score.filter(|_| self.returned)
    }
    pub fn status(&self) -> (&'static str, &'static str) {
        if self.returned {
            ("Dinilai", "success")
        } else if self.revision {
            ("Revisi", "warn")
        } else if !self.handed_in() {
            ("Belum", "error")
        } else if self.late {
            ("Terlambat", "warn")
        } else {
            ("Diserahkan", "info")
        }
    }
    pub fn student_status(&self, overdue: bool) -> (&'static str, &'static str) {
        if self.handed_in() {
            if self.late && !self.returned {
                ("Diserahkan terlambat", "warn")
            } else {
                self.status()
            }
        } else if self.revision {
            ("Perlu revisi", "warn")
        } else if overdue {
            ("Terlambat", "error")
        } else if !self.files.is_empty() {
            ("Draf", "warn")
        } else {
            ("Ditugaskan", "info")
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Grade {
    pub score: Option<u32>,
    pub levels: Vec<Option<u32>>,
    pub feedback: String,
    #[serde(default)]
    pub feedback_author: Id,
    #[serde(default)]
    pub revision_message: Id,
    pub notes: Vec<Note>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub file: String,
    pub page: usize,
    pub quote: String,
    /// UTF-16 position in the PDF text layer after removing whitespace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
    pub comment: Comment,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Comment {
    #[serde(default)]
    pub id: Id,
    pub author: Id,
    pub body: String,
    pub at: Timestamp,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Post {
    pub id: Id,
    pub content: Comment,
    pub pinned: bool,
    pub files: Vec<Attachment>,
    pub comments: Vec<Comment>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Event {
    pub id: Id,
    pub title: String,
    pub at: Timestamp,
    pub teachers_only: bool,
    #[serde(default)]
    pub author: Id,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calendar_order: Vec<u8>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Document {
    pub pages: Vec<String>,
    pub start: usize,
}
