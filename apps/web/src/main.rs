// RENIU Solar Platform — Leptos SSR Frontend
// Punto de entrada del servidor web

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::{http::header, routing::get, Router};
    use leptos::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use reniu_web::app::App;

    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "reniu_web=info".into()),
        )
        .init();

    let leptos_options = match get_configuration(None).await {
        Ok(conf) => conf.leptos_options,
        Err(_) => LeptosOptions::builder()
            .output_name("reniu")
            .site_addr(
                std::env::var("WEB_ADDR")
                    .unwrap_or_else(|_| "127.0.0.1:3000".to_string())
                    .parse::<std::net::SocketAddr>()
                    .expect("Invalid WEB_ADDR"),
            )
            .build(),
    };

    let addr = leptos_options.site_addr;
    let routes = generate_route_list(App);

    let app = Router::new()
        .route(
            "/pkg/reniu.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("style/main.scss"),
                )
            }),
        )
        .leptos_routes(&leptos_options, routes, App)
        .with_state(leptos_options);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("RENIU web server listening on http://{}", addr);
    axum::serve(listener, app.into_make_service()).await.unwrap();
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // Client-side entry point
}
