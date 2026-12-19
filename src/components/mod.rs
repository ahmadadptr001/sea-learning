mod class_actions;
pub use class_actions::*;
mod forms;
mod icons;
mod state;
pub use forms::*;
pub use icons::*;
pub use state::*;
mod attachments;
pub mod footer_basic;
pub mod navbar;
pub mod navbar_dashboard;
pub mod sidebar;
pub use attachments::*;
mod reader;
pub use reader::*;
mod autosave;
pub use autosave::*;
mod sharing;
pub use sharing::*;

pub fn user_cursor(
    name: impl Fn() -> String + Send + Sync + 'static,
) -> impl leptos::prelude::IntoView {
    use leptos::prelude::*;
    view! {
        <sea-user-cursor aria-hidden="true">
            <svg width="28" height="28" viewBox="0 0 28 28">
                <path d="M2.5 3.4Q1.7 1.25 3.85 2.3L24 12.1Q26.25 13.28 23.8 14.1L15.8 16Q15 16.2 14.7 17L11.65 24.25Q10.65 26.45 9.82 24.1Z"/>
            </svg>
            <span dir="auto">{name}</span>
            <i class="cursor-aim"><i></i><i></i><i></i><i></i></i>
            <i class="cursor-dot"></i>
        </sea-user-cursor>
    }
}
