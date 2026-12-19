use crate::{
    api,
    components::{navbar::Navbar, user_cursor},
    model::{Account, PublicTheme},
};
use leptos::{prelude::*, task::spawn_local, wasm_bindgen::JsCast};
use leptos_router::components::Outlet;

#[derive(Clone, Copy)]
pub struct PublicSession {
    appearance: Resource<Result<PublicTheme, ServerFnError>>,
    pub saving: RwSignal<bool>,
    pub error: RwSignal<String>,
}

impl PublicSession {
    fn theme(self) -> PublicTheme {
        self.appearance
            .get()
            .and_then(Result::ok)
            .unwrap_or_default()
    }

    pub fn active(self) -> bool {
        matches!(self.theme(), PublicTheme::Member { .. })
    }

    pub fn toggle_theme(self) {
        if self.saving.get_untracked() {
            return;
        }
        let previous = self
            .appearance
            .get_untracked()
            .and_then(Result::ok)
            .unwrap_or_default();
        let dark = match previous {
            PublicTheme::Guest(dark) | PublicTheme::Member { dark, .. } => !dark,
            PublicTheme::System => !window()
                .match_media("(prefers-color-scheme: dark)")
                .ok()
                .flatten()
                .is_some_and(|query| query.matches()),
        };
        self.error.set(String::new());
        let PublicTheme::Member { ref name, .. } = previous else {
            // This preference is separate from the session and from every account.
            let value = if dark { "dark" } else { "light" };
            let doc = document().unchecked_into::<web_sys::HtmlDocument>();
            let _ = doc.set_cookie(&format!(
                "sea_theme={value}; Path=/; Max-Age=31536000; SameSite=Lax"
            ));
            self.appearance.set(Some(Ok(PublicTheme::Guest(dark))));
            return;
        };
        self.saving.set(true);
        self.appearance.set(Some(Ok(PublicTheme::Member {
            dark,
            name: name.clone(),
        })));
        spawn_local(async move {
            if let Err(message) = api::account(Account::DarkMode(dark)).await {
                self.appearance.try_set(Some(Ok(previous)));
                self.error.try_set(message);
            }
            self.saving.try_set(false);
        });
    }
}

#[component]
pub fn PublicLayout() -> impl IntoView {
    let session = PublicSession {
        appearance: Resource::new_blocking(|| (), |_| api::load_public_theme()),
        saving: RwSignal::new(false),
        error: RwSignal::new(String::new()),
    };
    provide_context(session);
    Effect::new(move |_| {
        // Another tab can sign in, revoke this session or change its theme.
        let listener = window_event_listener(leptos::ev::focus, move |_| {
            if !session.saving.get_untracked() {
                session.appearance.refetch();
            }
        });
        on_cleanup(move || listener.remove());
    });
    view! {
        <Transition>
            <Show when=move || session.appearance.get().is_some()>
                <div class="public container"
                    class:dark=move || matches!(session.theme(), PublicTheme::Member { dark: true, .. } | PublicTheme::Guest(true))
                    class:system-theme=move || session.theme()==PublicTheme::System>
                    {user_cursor(move || match session.theme() {
                        PublicTheme::Member { name, .. } => name,
                        _ => "Tamu".into(),
                    })}
                    <Navbar/>
                    <main id="utama"><Outlet/></main>
                    <div class="snack" role="alert" hidden=move ||session.error.get().is_empty()>
                        {move ||session.error.get()}
                        <button class="btn text" on:click=move |_|session.error.set(String::new())>"Tutup"</button>
                    </div>
                </div>
            </Show>
        </Transition>
    }
}
