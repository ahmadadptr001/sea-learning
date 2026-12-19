use super::{close, icon, open, redirect, show_error};
use crate::{api, model::*};
use leptos::{prelude::*, task::spawn_local};
use leptos_router::hooks::use_navigate;
use std::{sync::Arc, time::Duration};

#[derive(Clone, Copy)]
pub enum Undo {
    Restore(Id),
    Archive(Id),
    Material(Id, Id),
    Task(Id, Id),
}
#[derive(Clone)]
struct Confirm {
    title: String,
    body: String,
    button: String,
    danger: bool,
    action: Arc<dyn Fn() + Send + Sync>,
}
fn focus_element(selector: &str) {
    use leptos::wasm_bindgen::JsCast;
    if let Ok(Some(el)) = document().query_selector(selector) {
        if let Ok(el) = el.dyn_into::<web_sys::HtmlElement>() {
            let _ = el.focus();
        }
    }
}
type Navigate = StoredValue<Box<dyn Fn(&str)>, LocalStorage>;
type Conversation = (Id, Thread, RwSignal<Vec<Comment>>);

#[derive(Clone, Copy)]
pub struct SidebarState(pub RwSignal<bool>);

#[derive(Clone, Copy)]
pub struct Ui {
    pub data: RwSignal<Arc<Workspace>>,
    pub notices: RwSignal<Vec<Notice>>,
    pub folded: RwSignal<bool>,
    pub drawer: RwSignal<bool>,
    pub mobile: RwSignal<bool>,
    pub leaving: RwSignal<Id>,
    pub busy: RwSignal<bool>,
    pub sharing: RwSignal<(String, String)>,
    pub calendar: RwSignal<Option<(chrono::NaiveDate, usize)>>,
    conversations: StoredValue<Vec<Conversation>>,
    navigate: Navigate,
    navigation: RwSignal<u64>,
    message: RwSignal<String>,
    undo: RwSignal<Option<Undo>>,
    tick: RwSignal<u64>,
    prompt: RwSignal<Option<Confirm>>,
}
impl Ui {
    pub fn new(mut w: Workspace) -> Self {
        let folded = expect_context::<SidebarState>().0;
        let drawer = RwSignal::new(false);
        let mobile = RwSignal::new(false);
        let user = w.me.id;
        Effect::new(move |_| {
            if let Ok(Some(storage)) = window().local_storage() {
                let collapsed = storage
                    .get_item(&format!("sea.sidebar.{user}"))
                    .ok()
                    .flatten();
                folded.set(collapsed.as_deref() == Some("1"));
            }
            let resize = move || {
                let small = window()
                    .inner_width()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1440.)
                    < 1024.;
                if small != mobile.get_untracked() {
                    mobile.set(small);
                    drawer.set(false);
                }
            };
            resize();
            let handle = window_event_listener(leptos::ev::resize, move |_| resize());
            let escape = window_event_listener(leptos::ev::keydown, move |e| {
                if e.key() == "Escape" && drawer.get_untracked() {
                    drawer.set(false);
                    request_animation_frame(move || focus_element(".hamburger"));
                }
            });
            on_cleanup(move || {
                handle.remove();
                escape.remove();
            });
        });
        let navigate = use_navigate();
        let go: Box<dyn Fn(&str)> = Box::new(move |path| navigate(path, Default::default()));
        Self {
            notices: RwSignal::new(std::mem::take(&mut w.notices)),
            data: RwSignal::new(Arc::new(w)),
            folded,
            drawer,
            mobile,
            leaving: RwSignal::new(0),
            busy: RwSignal::new(false),
            sharing: RwSignal::new((String::new(), String::new())),
            calendar: RwSignal::new(None),
            conversations: StoredValue::new(Vec::new()),
            navigate: StoredValue::new_local(go),
            navigation: RwSignal::new(0),
            message: RwSignal::new(String::new()),
            undo: RwSignal::new(None),
            tick: RwSignal::new(0),
            prompt: RwSignal::new(None),
        }
    }
    pub fn toggle_sidebar(self) {
        if self.mobile.get_untracked() {
            self.drawer.update(|open| *open = !*open);
            if self.drawer.get_untracked() {
                request_animation_frame(move || focus_element("#sidebar .close-drawer"));
            }
        } else {
            let collapsed = !self.folded.get_untracked();
            self.folded.set(collapsed);
            let user = self.data.with_untracked(|w| w.me.id);
            if let Ok(Some(storage)) = window().local_storage() {
                let _ = storage.set_item(
                    &format!("sea.sidebar.{user}"),
                    if collapsed { "1" } else { "0" },
                );
            }
        }
    }
    pub fn close_drawer(self) {
        self.drawer.set(false);
        request_animation_frame(move || focus_element(".hamburger"));
    }
    pub fn origin(self) -> String {
        self.data
            .with_untracked(|w| w.public_origin.clone())
            .unwrap_or_else(|| window().location().origin().unwrap_or_default())
    }
    pub fn uploading(self) -> bool {
        let active = document()
            .query_selector("input[data-upload][aria-busy=true]")
            .ok()
            .flatten()
            .is_some();
        if active {
            self.error("Tunggu hingga semua berkas selesai diunggah.");
        }
        active
    }
    /// Router links normally switch views immediately. Preserve the current
    /// form while an autosave is being debounced or sent to the server.
    pub fn guard_link(self, event: web_sys::MouseEvent) {
        use leptos::wasm_bindgen::JsCast;
        if event.default_prevented()
            || event.button() != 0
            || event.ctrl_key()
            || event.meta_key()
            || event.shift_key()
            || event.alt_key()
        {
            return;
        }
        let Some(target) = event
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        let Ok(Some(link)) =
            target.closest("a[href]:not([target]):not([download]):not([rel~=external])")
        else {
            return;
        };
        let Some(path) = link
            .get_attribute("href")
            .filter(|s| s.starts_with('/') && !s.starts_with("//"))
        else {
            return;
        };
        if Self::pending("[data-pending=true],input[data-upload][aria-busy=true]") {
            event.prevent_default();
            self.visit(path);
        } else {
            self.cancel_visit();
        }
    }
    fn pending(selector: &str) -> bool {
        document().query_selector(selector).ok().flatten().is_some()
    }
    pub fn cancel_visit(self) {
        self.navigation.update(|v| *v += 1);
    }
    pub fn visit(self, path: String) {
        self.cancel_visit();
        self.visit_when_ready(path, self.navigation.get_untracked(), 0);
    }
    fn visit_when_ready(self, path: String, serial: u64, attempt: u8) {
        if self.navigation.try_get_untracked() != Some(serial) {
            return;
        }
        let upload = Self::pending("input[data-upload][aria-busy=true]");
        let automatic = Self::pending("[data-pending=true][data-autosave=active]");
        if !upload && automatic && attempt < 100 {
            set_timeout(
                move || self.visit_when_ready(path, serial, attempt + 1),
                Duration::from_millis(80),
            );
        } else if upload || Self::pending("[data-pending=true]") {
            let reason = if upload {
                "Unggahan belum selesai. Jika Anda pergi, berkas yang sedang diunggah tidak akan dilampirkan."
            } else {
                "Perubahan belum tersimpan. Jika Anda pergi, perubahan terakhir bisa hilang."
            };
            self.confirm(
                "Tinggalkan halaman?",
                reason,
                "Tinggalkan halaman",
                true,
                move || self.go(&path),
            );
        } else {
            self.go(&path);
        }
    }
    pub fn go(self, path: &str) {
        self.cancel_visit();
        self.drawer.set(false);
        self.navigate.with_value(|f| f(path));
    }
    pub fn toast(self, message: impl Into<String>) {
        self.snack(message, None);
    }
    pub fn snack(self, message: impl Into<String>, undo: Option<Undo>) {
        if self.tick.is_disposed() {
            return;
        }
        self.message.set(message.into());
        self.undo.set(undo);
        let id = self.tick.get_untracked() + 1;
        self.tick.set(id);
        set_timeout(
            move || {
                if self.tick.try_get_untracked() == Some(id) {
                    self.message.set(String::new());
                }
            },
            Duration::from_secs(if undo.is_some() { 10 } else { 4 }),
        );
    }
    pub fn error(self, message: impl Into<String>) {
        let msg = message.into();
        if !show_error(&msg) {
            self.toast(msg);
        }
    }
    pub fn confirm(
        self,
        title: impl Into<String>,
        body: impl Into<String>,
        button: &str,
        danger: bool,
        action: impl Fn() + Send + Sync + 'static,
    ) {
        self.prompt.set(Some(Confirm {
            title: title.into(),
            body: body.into(),
            button: button.into(),
            danger,
            action: Arc::new(action),
        }));
        open("confirm");
    }
    pub fn copy(self, text: String) {
        if !window().is_secure_context() {
            self.toast(format!("Salin teks ini · {text}"));
            return;
        }
        spawn_local(async move {
            let result = wasm_bindgen_futures::JsFuture::from(
                window().navigator().clipboard().write_text(&text),
            )
            .await;
            if result.is_ok() {
                self.toast("Disalin ke papan klip");
            } else {
                self.toast(format!("Salin teks ini · {text}"));
            }
        });
    }
    pub fn edit(self, id: Id, action: Edit) {
        self.apply(id, action, None, None);
    }
    /// Notifications can change while a form, upload or document is active.
    /// Updating this small list must not remount the dashboard's current page.
    pub fn update_notices(self, workspace: &mut Workspace) {
        let notices = std::mem::take(&mut workspace.notices);
        if self.notices.try_with_untracked(|old| *old != notices) == Some(true) {
            self.notices.set(notices);
        }
    }
    pub fn observe_conversation(self, class: Id, thread: Thread, items: RwSignal<Vec<Comment>>) {
        self.conversations.update_value(|list| {
            list.retain(|(_, _, s)| !s.is_disposed());
            list.push((class, thread, items));
        });
    }
    /// Refresh just the open conversations while a student is writing or a
    /// teacher is grading. A full workspace replacement would reset that work.
    pub fn update_conversations(self, next: &Workspace) {
        self.conversations.update_value(|list| {
            list.retain(|&(id, thread, items)| {
                if items.is_disposed() {
                    return false;
                }
                let messages = next
                    .class(id)
                    .and_then(|c| match thread {
                        Thread::Post(post) => {
                            Some(&c.posts.iter().find(|p| p.id == post)?.comments)
                        }
                        Thread::Task(task) => Some(&c.task(task)?.comments),
                        Thread::Private { task, student } => {
                            Some(&c.task(task)?.work(student).messages)
                        }
                    })
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                if items.with_untracked(|existing| existing != messages) {
                    self.set_conversation(id, thread, items, messages.to_vec());
                }
                true
            })
        });
    }
    pub fn set_conversation(
        self,
        class: Id,
        thread: Thread,
        items: RwSignal<Vec<Comment>>,
        messages: Vec<Comment>,
    ) {
        self.data.update_untracked(|data| {
            let space = Arc::make_mut(data);
            if let Some(list) = space
                .classes
                .iter_mut()
                .find(|c| c.id == class)
                .and_then(|c| thread.messages(c))
            {
                *list = messages.clone();
                space.revision.clear();
            }
        });
        items.try_set(messages);
    }
    pub fn mark_read(self, notice: Id) {
        spawn_local(async move {
            match api::account(Account::Read { notice }).await {
                Ok(_) => {
                    self.notices.try_update(|list| {
                        for item in list.iter_mut().filter(|n| notice == 0 || n.id == notice) {
                            item.read = true;
                        }
                    });
                }
                Err(e) if !self.notices.is_disposed() => self.error(e),
                Err(_) => {}
            }
        });
    }
    pub fn dismiss_class_actions(self) {
        for dialog in super::open_dialogs() {
            dialog.close();
        }
        self.prompt.set(None);
        self.sharing.set(Default::default());
        self.drawer.set(false);
        self.undo.set(None);
    }
    pub fn apply(self, id: Id, action: Edit, to: Option<String>, undo: Option<Undo>) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        spawn_local(async move {
            let response = api::edit(id, action).await;
            self.finish(response, to, undo).await;
        });
    }
    pub async fn refresh(self) -> bool {
        match api::load_workspace().await {
            Ok(Some(mut w)) => {
                self.update_notices(&mut w);
                self.data.try_set(Arc::new(w));
                true
            }
            Ok(None) => {
                redirect("/masuk");
                false
            }
            Err(_) => {
                self.toast("Data gagal dimuat. Coba muat ulang.");
                false
            }
        }
    }
    pub async fn finish(self, result: api::Reply, to: Option<String>, undo: Option<Undo>) {
        if self.data.is_disposed() {
            return;
        }
        match result {
            Ok(r) => {
                close();
                if self.refresh().await {
                    if let Some(path) = to {
                        self.go(&path);
                    }
                    if !r.message.is_empty() {
                        self.snack(r.message, undo);
                    }
                }
            }
            Err(e) => self.error(e),
        }
        self.busy.try_set(false);
    }
}

pub fn feedback(ui: Ui) -> impl IntoView {
    let label = move |pick: fn(&Confirm) -> &str| {
        ui.prompt
            .with(|p| p.as_ref().map(|p| pick(p).to_owned()).unwrap_or_default())
    };
    view! {
        {super::share_dialog(ui)}
        {super::owner_leave_dialog(ui)}
        <div role="status" class="snack" hidden=move ||ui.message.get().is_empty()>
            {move ||ui.message.get()}
            <button type="button" hidden=move ||ui.undo.get().is_none() on:click=move |_|{
                match ui.undo.get_untracked() {
                    Some(Undo::Archive(id))=>ui.edit(id,Edit::Archive(false)),
                    Some(Undo::Restore(id))=>ui.edit(id,Edit::Archive(true)),
                    Some(Undo::Material(id,m))=>ui.apply(id,Edit::DeleteMaterial{id:m,undo:true},Some(format!("/dashboard/kelas/{id}/materi/{m}")),None),
                    Some(Undo::Task(id,t))=>ui.edit(id,Edit::DeleteTask{id:t,undo:true}),
                    _=>()
                }
                ui.undo.set(None);
            }>"Urungkan"</button>
            <button class="ib" aria-label="Tutup pesan" on:click=move |_|ui.message.set(String::new())>{icon("close",19)}</button>
        </div>
        <dialog id="confirm" class="modal" aria-labelledby="confirm-label">
            <h2 id="confirm-label">{move ||label(|p|&p.title)}</h2>
            <p>{move ||label(|p|&p.body)}</p>
            <div class="actions end">
                <button type="button" class="btn text" on:click=move |_| close()>"Batal"</button>
                <button type="button" class=move ||if ui.prompt.with(|c|c.as_ref().is_some_and(|p|p.danger)){"btn danger"}else{"btn primary"}
                    on:click=move |_|{close();if let Some(p)=ui.prompt.get_untracked(){(p.action)();}}>
                    {move ||label(|p|&p.button)}
                </button>
            </div>
        </dialog>
    }
}
