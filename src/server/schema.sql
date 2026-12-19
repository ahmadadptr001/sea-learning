PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    login TEXT NOT NULL COLLATE NOCASE,
    name TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('Guru', 'Siswa')),
    demo INTEGER NOT NULL DEFAULT 0,
    password TEXT NOT NULL DEFAULT '',
    recovery TEXT NOT NULL DEFAULT '',
    mfa TEXT NOT NULL DEFAULT '',
    pending_mfa TEXT NOT NULL DEFAULT '',
    changed INTEGER NOT NULL,
    prefs TEXT NOT NULL DEFAULT '{}',
    photo TEXT NOT NULL DEFAULT '',
    UNIQUE (demo, login)
);
CREATE TABLE IF NOT EXISTS sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    token TEXT NOT NULL UNIQUE,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    agent TEXT NOT NULL,
    created INTEGER NOT NULL,
    expires INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS sessions_user ON sessions(user_id);
CREATE TABLE IF NOT EXISTS classrooms (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    code TEXT NOT NULL UNIQUE COLLATE NOCASE,
    owner INTEGER NOT NULL REFERENCES users(id),
    info TEXT NOT NULL,
    color INTEGER NOT NULL,
    archived INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS members (
    classroom INTEGER NOT NULL REFERENCES classrooms(id) ON DELETE CASCADE,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    PRIMARY KEY (classroom,user_id)
);
CREATE INDEX IF NOT EXISTS user_classes ON members(user_id);
CREATE TABLE IF NOT EXISTS invites (
    token TEXT PRIMARY KEY,
    classroom INTEGER NOT NULL REFERENCES classrooms(id) ON DELETE CASCADE,
    login TEXT NOT NULL COLLATE NOCASE,
    role TEXT NOT NULL,
    expires INTEGER NOT NULL
);
-- Per-class ordering is kept separately from the content. JSON is the typed
-- payload for each item, including its own attachment and comment lists.
CREATE TABLE IF NOT EXISTS content (
    classroom INTEGER NOT NULL REFERENCES classrooms(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('topic','material','task','post','event')),
    id INTEGER NOT NULL,
    position INTEGER NOT NULL,
    payload TEXT NOT NULL,
    publish_at INTEGER,
    PRIMARY KEY (classroom, kind, id)
);
CREATE INDEX IF NOT EXISTS scheduled ON content(publish_at) WHERE publish_at IS NOT NULL;
CREATE TABLE IF NOT EXISTS task_edits (
    classroom INTEGER NOT NULL,
    user_id INTEGER NOT NULL,
    task INTEGER NOT NULL,
    payload TEXT NOT NULL,
    PRIMARY KEY (classroom, user_id, task),
    FOREIGN KEY (classroom, user_id) REFERENCES members (classroom, user_id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS work (
    classroom INTEGER NOT NULL REFERENCES classrooms(id) ON DELETE CASCADE,
    task INTEGER NOT NULL,
    student INTEGER NOT NULL REFERENCES users(id),
    payload TEXT NOT NULL,
    PRIMARY KEY (classroom, task, student)
);
CREATE INDEX IF NOT EXISTS student_work ON work(student, classroom);
CREATE TABLE IF NOT EXISTS files (
    key TEXT PRIMARY KEY,
    owner INTEGER NOT NULL REFERENCES users(id),
    classroom INTEGER REFERENCES classrooms(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    size INTEGER NOT NULL,
    uploaded INTEGER NOT NULL,
    preview TEXT,
    digest TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS class_files ON files(classroom);
-- A submission must refer to the exact bytes that passed the local scan.
CREATE TABLE IF NOT EXISTS answer_scans (
    file_key TEXT PRIMARY KEY REFERENCES files(key) ON DELETE CASCADE,
    digest TEXT NOT NULL,
    checked_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS notices (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    classroom INTEGER REFERENCES classrooms(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    href TEXT NOT NULL,
    created INTEGER NOT NULL,
    seen INTEGER NOT NULL DEFAULT 0,
    dedup TEXT,
    UNIQUE (user_id, dedup)
);
CREATE INDEX IF NOT EXISTS user_notices ON notices(user_id, id);
CREATE TABLE IF NOT EXISTS mail (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    recipient TEXT NOT NULL,
    title TEXT NOT NULL,
    href TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    retry INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
