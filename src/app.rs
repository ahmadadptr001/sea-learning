use crate::layouts::{dashboard_layout::DashboardLayout, public_layout::PublicLayout};
use crate::pages::{about::Article, help::HelpPage, home::HomePage, login::LoginPage};
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{ParentRoute, Route, Router, Routes},
    path,
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="id">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <meta name="description" content="Unggah materi, bagikan tugas, dan beri umpan balik di Sea Learning."/>
                <link rel="icon" href="/favicon.ico?v=2" type="image/x-icon"/>
                <link rel="preload" href="/fonts/dm-sans.woff2" r#as="font" type="font/woff2" crossorigin="anonymous"/>
                <link rel="preload" href="/fonts/roboto.woff2" r#as="font" type="font/woff2" crossorigin="anonymous"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <script src="/browser.js" defer></script>
                <script type="module" src="/user-cursor.js"></script>
                <script type="module" src="/agenda-folder.js"></script>
                <script type="module" src="/reorder.js"></script>
                <script type="module" src="/document-viewer.js"></script>
                <MetaTags/>
            </head>
            <body><App/></body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    // /dashboard and /dashboard/* can mount separate layouts. The user's
    // desktop navigation choice belongs to the app, not to a single route.
    provide_context(crate::components::SidebarState(RwSignal::new(false)));
    view! {
        <Stylesheet id="leptos" href="/pkg/sea-learning.css"/>
        <Title text="Sea Learning"/>
        <Router>
            <Routes fallback=not_found>
                <ParentRoute path=path!("") view=PublicLayout>
                    <Route path=path!("") view=HomePage/>
                    <Route path=path!("bantuan") view=HelpPage/>
                    <Route path=path!("bantuan/:artikel") view=Article/>
                    <Route path=path!("tentang") view=Article/>
                    <Route path=path!("privasi") view=Article/>
                    <Route path=path!("ketentuan") view=Article/>
                </ParentRoute>
                <Route path=path!("masuk") view=LoginPage/>
                <Route path=path!("daftar") view=LoginPage/>
                <Route path=path!("pemulihan") view=LoginPage/>
                <Route path=path!("dashboard") view=DashboardLayout/>
                <Route path=path!("dashboard/*halaman") view=DashboardLayout/>
            </Routes>
        </Router>
        <aside id="uploads" aria-label="Progres unggahan" aria-live="polite" hidden></aside>
    }
}

pub fn not_found() -> impl IntoView {
    view! {<section class="empty"><h1>"Halaman tidak ditemukan"</h1><p>"Periksa alamat atau kembali ke beranda."</p><a class="btn primary" href="/">"Beranda"</a></section>}
}
