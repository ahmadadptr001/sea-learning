use super::{brand, icon};
use leptos::prelude::*;

#[component]
pub fn Navbar() -> impl IntoView {
    let expanded = RwSignal::new(false);
    let session = expect_context::<crate::layouts::public_layout::PublicSession>();
    view! {
        <header class="public-header">
            <a class="skip" href="#utama">"Langsung ke isi"</a>
            <button class="ib public-burger" aria-label="Menu" aria-expanded=move ||expanded.get().to_string() aria-controls="public-menu"
                on:click=move |_| expanded.update(|v|*v = !*v)>{icon("menu",23)}</button>
            {brand(false)}
            <nav id="public-menu" aria-label="Menu situs" class:visible=move ||expanded.get()
                on:click=move |_| expanded.set(false)>
                <a class="btn text" href="/#produk">"Produk"</a>
                <a class="btn text" href="/#guru">"Untuk guru"</a>
                <a class="btn text" href="/#siswa">"Untuk siswa"</a>
                <a class="btn text" href="/bantuan">"Bantuan"</a>
            </nav>
            <div class="actions">
                <button type="button" class="ib theme-toggle" disabled=move ||session.saving.get()
                    on:click=move |_|session.toggle_theme()>
                    <span class="to-dark" title="Aktifkan mode gelap">
                        {icon("moon",21)}<span class="sr">"Aktifkan mode gelap"</span>
                    </span>
                    <span class="to-light" title="Aktifkan mode terang">
                        {icon("sun",21)}<span class="sr">"Aktifkan mode terang"</span>
                    </span>
                </button>
                <Suspense>
                    {move ||if session.active() {
                        view!{<a class="btn primary dashboard-link" href="/dashboard">{icon("home",18)}"Dashboard"</a>}.into_any()
                    } else {
                        view!{
                            <a class="btn text" href="/daftar">"Daftar"</a>
                            <a class="btn primary try" href="/masuk">"Coba gratis"</a>
                        }.into_any()
                    }}
                </Suspense>
            </div>
        </header>
    }
}
