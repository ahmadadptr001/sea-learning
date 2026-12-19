#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use sea_learning::{
        app::{shell, App},
        server,
    };

    let options = get_configuration(None)
        .expect("Konfigurasi Leptos")
        .leptos_options;
    let addr = options.site_addr;
    let root = std::env::var_os("LUMINA_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "data".into());
    let db = server::Database::open(root, server::demo_enabled()).expect("Database Sea Learning");
    server::background(db.clone());
    let api = server::router(db.clone());
    let routes = generate_route_list(App);
    let app = Router::new()
        .leptos_routes_with_context(&options, routes, move || provide_context(db.clone()), {
            let options = options.clone();
            move || shell(options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(options)
        .merge(api)
        .layer(axum::middleware::from_fn(server::protect));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Alamat tidak tersedia");
    println!("Sea Learning berjalan di http://{addr}");
    axum::serve(listener, app)
        .await
        .expect("Server Sea Learning");
}
#[cfg(not(feature = "ssr"))]
fn main() {}
