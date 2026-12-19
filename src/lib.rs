#![recursion_limit = "256"]

pub mod api;
pub mod app;
pub mod components;
pub mod layouts;
pub mod model;
pub mod pages;
#[cfg(feature = "ssr")]
pub mod server;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
    if let Some(el) = leptos::prelude::document().document_element() {
        let _ = el.set_attribute("data-hydrated", "true");
    }
}
