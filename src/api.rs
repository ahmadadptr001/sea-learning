use crate::model::*;
use leptos::prelude::*;

#[server]
pub async fn load_workspace() -> Result<Option<Workspace>, ServerFnError> {
    let db = expect_context::<crate::server::Database>();
    let headers = leptos_axum::extract::<axum::http::HeaderMap>().await?;
    crate::server::workspace(db, headers)
        .await
        .map_err(|_| ServerFnError::new("Gagal memuat ruang kelas."))
}

#[server]
pub async fn workspace_since(revision: String) -> Result<WorkspaceUpdate, ServerFnError> {
    Ok(match load_workspace().await? {
        None => WorkspaceUpdate::SignedOut,
        Some(w) if w.revision == revision => WorkspaceUpdate::Current,
        Some(w) => WorkspaceUpdate::Changed(Box::new(w)),
    })
}

#[server]
pub async fn load_public_theme() -> Result<PublicTheme, ServerFnError> {
    let db = expect_context::<crate::server::Database>();
    let headers = leptos_axum::extract::<axum::http::HeaderMap>().await?;
    crate::server::public_theme(db, headers)
        .await
        .map_err(|_| ServerFnError::new("Gagal memeriksa sesi."))
}

#[server]
pub async fn has_demo() -> Result<bool, ServerFnError> {
    Ok(crate::server::demo_enabled())
}

#[server]
pub async fn preview_instructions(text: String) -> Result<String, ServerFnError> {
    if text.len() > 100_000 {
        return Err(ServerFnError::new("Instruksi terlalu panjang."));
    }
    Ok(crate::server::clean_instructions(&text))
}

pub type Reply = Result<ResponseData, String>;
const OFFLINE: &str = "Koneksi terputus. Periksa jaringan dan coba lagi.";

async fn send(endpoint: &str, payload: &impl serde::Serialize) -> Reply {
    let res = gloo_net::http::Request::post(endpoint)
        .header("x-lumina", "1")
        .json(payload)
        .map_err(|_| "Data tidak valid.")?
        .send()
        .await
        .map_err(|_| OFFLINE)?;
    let ok = res.ok();
    let status = res.status();
    let data: ResponseData = res.json().await.map_err(|_| {
        if status == 413 {
            "Data terlalu besar."
        } else {
            "Permintaan tidak dapat diproses."
        }
    })?;
    if ok {
        Ok(data)
    } else {
        Err(data.message)
    }
}
pub async fn account(input: Account) -> Reply {
    send("/api/akun", &input).await
}
pub async fn change(command: Command) -> Reply {
    send("/api/aksi", &command).await
}
pub async fn edit(id: Id, action: Edit) -> Reply {
    // Only animate a confirmed, successful removal on its original page.
    let paper = match &action {
        Edit::DeleteComment { comment, .. } => Some(format!("comment-{comment}")),
        Edit::DeleteNote { comment, .. } => Some(format!("note-{comment}")),
        Edit::DeleteFeedback { task, student, .. } => Some(format!("feedback-{task}-{student}")),
        Edit::DeleteTask { id, undo: false } => Some(format!("task-{id}")),
        Edit::DeleteMaterial { id, undo: false } => Some(format!("material-{id}")),
        Edit::DeletePost { id } => Some(format!("post-{id}")),
        Edit::DeleteEvent { id: event } => Some(format!("event-{id}-{event}")),
        _ => None,
    }
    .and_then(|key| {
        document()
            .query_selector(&format!("[data-paper='{key}']"))
            .ok()
            .flatten()
    });
    let reply = change(Command::Class { class: id, action }).await;
    if reply.is_ok() {
        if let Some(element) = paper.filter(|el| el.is_connected()) {
            if let Ok(event) = web_sys::Event::new("sea-paper-delete") {
                let _ = element.dispatch_event(&event);
            }
        }
    }
    reply
}
pub async fn document_text(key: &str) -> Result<Document, String> {
    let res = gloo_net::http::Request::get(&format!("/api/dokumen/{key}"))
        .send()
        .await
        .map_err(|_| OFFLINE)?;
    if !res.ok() {
        return Err("Dokumen tidak tersedia.".into());
    }
    res.json().await.map_err(|_| "Gagal membaca berkas.".into())
}
