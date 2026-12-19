use super::*;

fn remember_by_default() -> bool {
    true
}

#[derive(Serialize, Deserialize)]
pub enum Account {
    Register {
        name: String,
        login: String,
        password: String,
        role: Role,
    },
    Login {
        login: String,
        password: String,
        otp: String,
        #[serde(default = "remember_by_default")]
        remember: bool,
    },
    Demo {
        role: Role,
    },
    Recover {
        login: String,
        code: String,
        password: String,
    },
    Logout,
    Preferences(Preferences),
    DarkMode(bool),
    SidebarOrder(Vec<Id>),
    Profile {
        name: String,
        photo: String,
    },
    ChangePassword {
        old: String,
        new: String,
    },
    SetupMfa {
        password: String,
    },
    ConfirmMfa {
        otp: String,
    },
    DisableMfa {
        password: String,
        otp: String,
    },
    Revoke {
        session: Id,
    },
    Read {
        notice: Id,
    },
}

#[derive(Serialize, Deserialize)]
pub enum Command {
    Create(Settings),
    Join { code: String },
    PreviewJoin { code: String },
    Accept { token: String },
    Class { class: Id, action: Edit },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgendaItem {
    Event(Id),
    Task(Id),
    Material(Id),
}
impl Default for AgendaItem {
    fn default() -> Self {
        Self::Event(0)
    }
}

#[derive(Serialize, Deserialize)]
pub enum Edit {
    Settings(Settings),
    ResetCode,
    Archive(bool),
    Leave {
        successor: Option<Id>,
    },
    Delete {
        name: String,
    },
    Invite {
        role: Role,
        login: String,
    },
    Remove {
        people: Vec<Id>,
    },
    Topic {
        id: Id,
        name: String,
    },
    DeleteTopic {
        id: Id,
    },
    MoveTopic {
        id: Id,
        before: Id,
    },
    Material {
        id: Id,
        topic: Id,
        title: String,
        file: Option<Attachment>,
        state: Visibility,
        at: Timestamp,
        download: bool,
    },
    MoveMaterial {
        id: Id,
        topic: Id,
        before: Id,
    },
    DeleteMaterial {
        id: Id,
        undo: bool,
    },
    Open {
        id: Id,
    },
    MaterialNote {
        id: Id,
        note: Note,
    },
    Post {
        id: Id,
        body: String,
        files: Vec<Attachment>,
    },
    Pin {
        id: Id,
    },
    DeletePost {
        id: Id,
    },
    Comment {
        thread: Thread,
        body: String,
    },
    DeleteComment {
        thread: Thread,
        comment: Id,
    },
    DeleteNote {
        target: NoteTarget,
        comment: Id,
    },
    DeleteFeedback {
        task: Id,
        student: Id,
        version: usize,
    },
    SaveTask {
        task: Box<Task>,
        mode: SaveMode,
    },
    DiscardEdit {
        id: Id,
    },
    DeleteTask {
        id: Id,
        undo: bool,
    },
    Submit {
        id: Id,
        files: Vec<Attachment>,
        mode: SubmitMode,
    },
    Grade {
        task: Id,
        student: Id,
        version: usize,
        grade: Grade,
        mode: GradeMode,
    },
    Remind {
        task: Id,
        student: Id,
    },
    Event {
        title: String,
        at: Timestamp,
        teachers_only: bool,
    },
    DeleteEvent {
        id: Id,
    },
    MoveAgenda {
        item: AgendaItem,
        from: Timestamp,
        days: i32,
        order: Vec<u8>,
    },
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum Thread {
    Post(Id),
    Task(Id),
    Private { task: Id, student: Id },
}
impl Thread {
    pub fn messages(self, class: &mut Class) -> Option<&mut Vec<Comment>> {
        Some(match self {
            Self::Post(id) => &mut class.posts.iter_mut().find(|p| p.id == id)?.comments,
            Self::Task(id) => &mut class.tasks.iter_mut().find(|t| t.id == id)?.comments,
            Self::Private { task, student } => {
                &mut class
                    .tasks
                    .iter_mut()
                    .find(|t| t.id == task)?
                    .works
                    .entry(student)
                    .or_default()
                    .messages
            }
        })
    }
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum NoteTarget {
    Material(Id),
    Grade {
        task: Id,
        student: Id,
        version: usize,
    },
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SaveMode {
    Auto,
    Draft,
    Publish,
    Schedule(Timestamp),
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubmitMode {
    Draft,
    Submit,
    Withdraw,
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GradeMode {
    Draft,
    Return,
    Revise,
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct ResponseData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<Role>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<Box<Note>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comments: Option<Vec<Comment>>,
    pub id: Id,
    pub message: String,
    pub value: String,
}
impl ResponseData {
    pub fn message(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Default::default()
        }
    }
    pub fn id(id: Id, message: impl Into<String>) -> Self {
        Self {
            id,
            ..Self::message(message)
        }
    }
    pub fn value(value: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            ..Self::message(message)
        }
    }
}
