use crate::{api, components::Ui, model::*};
use leptos::{prelude::*, task::spawn_local};
use std::{sync::Arc, time::Duration};

type Saved = StoredValue<Arc<dyn Fn(&ResponseData) + Send + Sync>>;

/// Debounce local changes, serialize writes, and always build a final request
/// *after* any in-flight insert returns its id. No delayed draft can overwrite
/// a publication, grade return, or submission.
#[derive(Clone, Copy)]
pub struct Autosave<M: Copy + Send + Sync + 'static> {
    ui: Ui,
    class: Id,
    mode: M,
    zone: i32,
    request: StoredValue<Arc<dyn Fn(M) -> Edit + Send + Sync>>,
    saved: Saved,
    sequence: RwSignal<u64>,
    pub pending: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<bool>,
    pub status: RwSignal<String>,
}

impl<M: Copy + Send + Sync + 'static> Autosave<M> {
    pub fn new(
        ui: Ui,
        class: Id,
        mode: M,
        initial: String,
        request: impl Fn(M) -> Edit + Send + Sync + 'static,
        saved: impl Fn(&ResponseData) + Send + Sync + 'static,
    ) -> Self {
        Self {
            ui,
            class,
            mode,
            zone: ui.data.with_untracked(|w| w.prefs.zone),
            request: StoredValue::new(Arc::new(request)),
            saved: StoredValue::new(Arc::new(saved)),
            sequence: RwSignal::new(0),
            pending: RwSignal::new(false),
            saving: RwSignal::new(false),
            failed: RwSignal::new(false),
            status: RwSignal::new(initial),
        }
    }
    pub fn state(self) -> &'static str {
        if self.failed.get() {
            "failed"
        } else {
            "active"
        }
    }
    pub fn change(self) {
        let version = self.sequence.get_untracked() + 1;
        self.sequence.set(version);
        self.pending.set(true);
        self.failed.set(false);
        self.status.set("Menyimpan…".into());
        set_timeout(move || self.flush(version), Duration::from_millis(460));
    }
    fn flush(self, version: u64) {
        if self.sequence.try_get_untracked() != Some(version) || !self.pending.get_untracked() {
            return;
        }
        if self.saving.get_untracked() || self.ui.busy.get_untracked() {
            set_timeout(move || self.flush(version), Duration::from_millis(100));
            return;
        }
        self.saving.set(true);
        let action = self.request.with_value(|f| f(self.mode));
        spawn_local(async move {
            let result = api::edit(self.class, action).await;
            if self.sequence.is_disposed() {
                return;
            }
            self.saving.set(false);
            if let Ok(data) = &result {
                self.saved.with_value(|f| f(data));
            }
            if self.sequence.get_untracked() != version {
                return;
            }
            match result {
                Ok(_) => {
                    self.pending.set(false);
                    self.failed.set(false);
                    self.status.set(format!(
                        "Tersimpan {}",
                        time(chrono::Utc::now().timestamp(), self.zone)
                    ));
                }
                Err(e) => {
                    self.failed.set(true);
                    self.status.set("Gagal menyimpan · Coba lagi".into());
                    self.ui.error(e);
                }
            }
        });
    }
    pub fn finish(self, mode: M, destination: Option<String>) {
        if self.ui.busy.get_untracked() {
            return;
        }
        if self.ui.uploading() {
            return;
        }
        self.ui.busy.set(true);
        self.finish_when_ready(mode, destination);
    }
    fn finish_when_ready(self, mode: M, destination: Option<String>) {
        if self.saving.is_disposed() {
            self.ui.busy.try_set(false);
            return;
        }
        if self.saving.get_untracked() {
            set_timeout(
                move || self.finish_when_ready(mode, destination),
                Duration::from_millis(80),
            );
            return;
        }
        let action = self.request.with_value(|f| f(mode));
        spawn_local(async move {
            let result = api::edit(self.class, action).await;
            if result.is_ok() {
                self.pending.try_set(false);
            } else if self.pending.try_get_untracked() == Some(true) {
                self.change();
            }
            self.ui.finish(result, destination, None).await;
        });
    }
}
