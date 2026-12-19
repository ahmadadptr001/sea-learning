//! All state transitions, access checks and persistence live on the server.
mod account;
mod answers;
mod classroom;
mod db;
mod demo;
mod export;
mod files;
mod notifications;
mod preview;
mod tasks;
#[cfg(test)]
mod tests;
pub fn clean_instructions(text: &str) -> String {
    tasks::clean(text)
}

use crate::model::*;
use axum::{
    extract::{DefaultBodyLimit, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
pub use db::Database;
pub use demo::enabled as demo_enabled;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{de::DeserializeOwned, Serialize};
use sha2::{Digest, Sha256};
use std::{path::PathBuf, sync::Arc, time::Duration};

pub type Result<T> = std::result::Result<T, Problem>;

trait QueryExists {
    fn exists(&self, sql: &str, args: impl rusqlite::Params) -> rusqlite::Result<bool>;
}
impl QueryExists for Connection {
    fn exists(&self, sql: &str, args: impl rusqlite::Params) -> rusqlite::Result<bool> {
        self.prepare(sql)?.exists(args)
    }
}

#[derive(Debug)]
pub struct Problem(StatusCode, String);
impl Problem {
    fn invalid(message: impl Into<String>) -> Self {
        Self(StatusCode::BAD_REQUEST, message.into())
    }
    fn login() -> Self {
        Self(
            StatusCode::UNAUTHORIZED,
            "Sesi berakhir. Silakan masuk kembali.".into(),
        )
    }
    fn denied() -> Self {
        Self(
            StatusCode::FORBIDDEN,
            "Anda tidak memiliki akses untuk tindakan ini.".into(),
        )
    }
    fn missing() -> Self {
        Self(StatusCode::NOT_FOUND, "Data tidak ditemukan.".into())
    }
    fn conflict() -> Self {
        Self(
            StatusCode::CONFLICT,
            "Data sudah berubah. Muat ulang sebelum melanjutkan.".into(),
        )
    }
    fn system(e: impl std::fmt::Display) -> Self {
        eprintln!("Sea Learning: {e}");
        Self(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Ada kendala di server. Silakan coba lagi.".into(),
        )
    }
}
impl From<rusqlite::Error> for Problem {
    fn from(e: rusqlite::Error) -> Self {
        if matches!(e, rusqlite::Error::QueryReturnedNoRows) {
            Self::missing()
        } else {
            Self::system(e)
        }
    }
}
impl From<std::io::Error> for Problem {
    fn from(e: std::io::Error) -> Self {
        Self::system(e)
    }
}
impl From<serde_json::Error> for Problem {
    fn from(e: serde_json::Error) -> Self {
        Self::system(e)
    }
}
impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        (self.0, Json(ResponseData::message(self.1))).into_response()
    }
}

fn ensure(ok: bool, message: &'static str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Problem::invalid(message))
    }
}
fn allow(ok: bool) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Problem::denied())
    }
}
fn required(value: &str, max: usize) -> Result<String> {
    let s = value.trim();
    ensure(!s.is_empty(), "Lengkapi semua kolom wajib.")?;
    ensure(s.chars().count() <= max, "Teks terlalu panjang.")?;
    Ok(s.to_owned())
}
fn public_origin() -> Option<String> {
    let base = std::env::var("LUMINA_BASE_URL").ok()?;
    let url = url::Url::parse(base.trim()).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && url.has_host()
        && url.username().is_empty()
        && url.password().is_none()
        && url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none())
    .then(|| url.origin().ascii_serialization())
}
fn now() -> Timestamp {
    chrono::Utc::now().timestamp()
}
fn token() -> String {
    rand::random::<[u8; 32]>()
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect()
}
fn next_id() -> Id {
    rand::random_range(1_000_000i64..9_007_199_254_740_991)
}
fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn json<T: Serialize + ?Sized>(value: &T) -> Result<String> {
    Ok(serde_json::to_string(value)?)
}
fn parse<T: DeserializeOwned>(value: &str) -> Result<T> {
    Ok(serde_json::from_str(value)?)
}
fn cookie_value<'a>(headers: &'a HeaderMap, prefix: &str) -> Option<&'a str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|s| s.split(';'))
        .find_map(|s| s.trim().strip_prefix(prefix))
}
fn cookie(headers: &HeaderMap) -> String {
    hash(cookie_value(headers, "lumina=").unwrap_or_default())
}

pub fn router(db: Database) -> Router {
    Router::new()
        .route("/api/akun", post(account::handle))
        .route("/api/aksi", post(change))
        .route(
            "/api/jawaban/{class}/{task}",
            post(files::answer).layer(DefaultBodyLimit::max(MAX_ANSWER_BYTES as usize + 65536)),
        )
        .route(
            "/api/unggah/{class}",
            post(files::upload).layer(DefaultBodyLimit::max(MAX_FILE_BYTES as usize + 65536)),
        )
        .route("/api/dokumen/{key}", get(files::document))
        .route("/api/pratinjau/{key}", get(preview::show))
        .route("/berkas/{key}", get(files::download))
        .route("/ekspor/{class}", get(export::download))
        .route_layer(axum::middleware::from_fn(same_site))
        .with_state(db)
}

async fn same_site(request: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let headers = request.headers();
    if request.method() == axum::http::Method::POST
        && (headers.get("x-lumina").is_none_or(|s| s != "1")
            || headers
                .get("sec-fetch-site")
                .is_some_and(|v| v != "same-origin"))
    {
        return Problem::denied().into_response();
    }
    next.run(request).await
}

pub async fn protect(request: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let mut response = next.run(request).await;
    let h = response.headers_mut();
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        header::X_FRAME_OPTIONS,
        HeaderValue::from_static("SAMEORIGIN"),
    );
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    if !h.contains_key(header::CACHE_CONTROL) {
        h.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, no-store"),
        );
    }
    response
}

async fn change(
    State(db): State<Database>,
    headers: HeaderMap,
    Json(command): Json<Command>,
) -> Result<Json<ResponseData>> {
    let key = cookie(&headers);
    if let Command::Class {
        class,
        action: Edit::Submit { id, files, mode },
    } = &command
    {
        if *mode != SubmitMode::Withdraw {
            answers::check_legacy(&db, key.clone(), *class, *id, files).await?;
        }
    }
    db.run(move |con| {
        let tx = con.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let me = db::user(&tx, &key)?;
        let result = classroom::apply(&tx, &me, command)?;
        tx.commit()?;
        Ok(Json(result))
    })
    .await
}

pub async fn public_theme(db: Database, headers: HeaderMap) -> Result<PublicTheme> {
    let guest = match cookie_value(&headers, "sea_theme=") {
        Some("dark") => PublicTheme::Guest(true),
        Some("light") => PublicTheme::Guest(false),
        _ => PublicTheme::System,
    };
    let key = cookie(&headers);
    if key == hash("") {
        return Ok(guest);
    }
    db.run(move |con| match db::user(con, &key) {
        Ok(me) => Ok(PublicTheme::Member {
            dark: account::read_preferences(con, me.id)?.dark,
            name: me.cursor_name(),
        }),
        Err(Problem(StatusCode::UNAUTHORIZED, _)) => Ok(guest),
        Err(e) => Err(e),
    })
    .await
}

pub async fn workspace(db: Database, headers: HeaderMap) -> Result<Option<Workspace>> {
    let key = cookie(&headers);
    db.run(move |con| {
        notifications::publish_due(con)?;
        let tx = con.transaction()?;
        let me = match db::user(&tx, &key) {
            Ok(p) => p,
            Err(Problem(StatusCode::UNAUTHORIZED, _)) => return Ok(None),
            Err(e) => return Err(e),
        };
        let space = db::workspace(&tx, me, &key)?;
        tx.commit()?;
        Ok(Some(space))
    })
    .await
}

pub fn background(db: Database) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(15));
        let mut tick = 0;
        loop {
            interval.tick().await;
            let store = db.clone();
            if let Err(error) = db
                .run(move |con| {
                    notifications::publish_due(con)?;
                    if tick % 4 == 0 {
                        notifications::reminders(con)?;
                    }
                    if tick % 240 == 0 {
                        con.execute("DELETE FROM sessions WHERE expires < ?1", [now()])?;
                        con.execute("DELETE FROM invites WHERE expires < ?1", [now()])?;
                        files::cleanup(con, &store)?;
                    }
                    notifications::deliver(con)
                })
                .await
            {
                eprintln!("Pemrosesan berkala: {error:?}");
            }
            tick = (tick + 1) % 240;
        }
    });
}
