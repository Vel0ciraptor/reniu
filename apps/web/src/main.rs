// RENIU Solar Platform — Leptos SSR Frontend
// Punto de entrada del servidor web.
//
// Este binario sirve la web pública y, además, monta el router del API cuando
// hay base de datos configurada. Así un solo contenedor puede atender:
//   - la web institucional,
//   - `/api/*`,
//   - login/logout,
//   - formulario de contacto.

// ─── Acciones web (login, logout y contacto) ─────────────────────────────────
// Los formularios HTML envían datos form-encoded. La API acepta JSON, así que
// estas acciones validan contra la misma base de datos y responden con HTML.
#[cfg(feature = "ssr")]
mod auth {
    use axum::{
        extract::Extension,
        http::StatusCode,
        response::{Html, IntoResponse, Redirect, Response},
        Form,
    };
    use axum_extra::extract::cookie::{Cookie, SameSite};
    use axum_extra::extract::CookieJar;
    use serde::Deserialize;
    use time::Duration;

    use reniu_authentication::{
        authenticate, create_session, invalidate_session, LoginRequest, SESSION_COOKIE_NAME,
        SESSION_DURATION_DAYS,
    };
    use reniu_database::DbPool;

    #[derive(Debug, Deserialize)]
    pub struct LoginForm {
        pub email: String,
        pub password: String,
    }

    pub async fn login_action(
        Extension(pool): Extension<Option<DbPool>>,
        jar: CookieJar,
        Form(form): Form<LoginForm>,
    ) -> Response {
        let Some(pool) = pool else {
            return message_page(
                StatusCode::SERVICE_UNAVAILABLE,
                "Base de datos no configurada",
                "El acceso al sistema no está disponible en este momento.",
            );
        };

        let request = LoginRequest {
            email: form.email.trim().to_string(),
            password: form.password,
        };

        let user = match authenticate(&pool, &request).await {
            Ok(user) => user,
            Err(_) => return login_error(),
        };

        let session = match create_session(&pool, user.id, None, None).await {
            Ok(session) => session,
            Err(error) => {
                tracing::error!("Error creando sesión: {error}");
                return login_error();
            }
        };

        let cookie = Cookie::build((SESSION_COOKIE_NAME, session.token))
            .http_only(true)
            .secure(cookie_secure())
            .same_site(SameSite::Lax)
            .max_age(Duration::days(SESSION_DURATION_DAYS))
            .path("/")
            .build();

        let is_admin = reniu_authorization::has_permission(
            &pool,
            user.id,
            &reniu_authorization::Permission::AdminFull,
        )
        .await
        .unwrap_or(false);

        let dest = if is_admin { "/admin" } else { "/app/cotizador" };
        (jar.add(cookie), Redirect::to(dest)).into_response()
    }

    pub async fn logout_action(
        Extension(pool): Extension<Option<DbPool>>,
        jar: CookieJar,
    ) -> Response {
        if let (Some(pool), Some(cookie)) = (pool, jar.get(SESSION_COOKIE_NAME)) {
            let _ = invalidate_session(&pool, cookie.value()).await;
        }

        let removal = Cookie::build((SESSION_COOKIE_NAME, ""))
            .path("/")
            .max_age(Duration::seconds(-1))
            .build();

        (jar.add(removal), Redirect::to("/app/login")).into_response()
    }

    #[derive(Debug, Deserialize)]
    pub struct ContactForm {
        pub full_name: String,
        pub phone: String,
        pub email: Option<String>,
        pub project_type: Option<String>,
        pub message: String,
        pub privacy_accepted: Option<String>,
    }

    pub async fn contact_action(
        Extension(pool): Extension<Option<DbPool>>,
        Form(form): Form<ContactForm>,
    ) -> Response {
        let Some(pool) = pool else {
            return message_page(
                StatusCode::SERVICE_UNAVAILABLE,
                "Servicio no disponible",
                "El formulario no está disponible en este momento.",
            );
        };

        if form.privacy_accepted.is_none() {
            return message_page(
                StatusCode::BAD_REQUEST,
                "Revisa el formulario",
                "Debe aceptar la política de privacidad.",
            );
        }

        if form.full_name.trim().is_empty()
            || form.phone.trim().is_empty()
            || form.message.trim().is_empty()
        {
            return message_page(
                StatusCode::BAD_REQUEST,
                "Revisa el formulario",
                "Nombre, teléfono y mensaje son obligatorios.",
            );
        }

        let email = form
            .email
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let project_type = form
            .project_type
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());

        let result = sqlx::query(
            "INSERT INTO contact_requests
                (full_name, phone, email, project_type, message, privacy_accepted)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(form.full_name.trim())
        .bind(form.phone.trim())
        .bind(email)
        .bind(project_type)
        .bind(form.message.trim())
        .bind(true)
        .execute(&pool)
        .await;

        match result {
            Ok(_) => message_page(
                StatusCode::OK,
                "Solicitud enviada",
                "Gracias por contactarnos. Nos comunicaremos con usted a la brevedad.",
            ),
            Err(error) => {
                tracing::error!("Error guardando solicitud de contacto: {error}");
                message_page(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "No se pudo enviar",
                    "Ocurrió un error al guardar su solicitud. Intente nuevamente.",
                )
            }
        }
    }

    /// La cookie debe ser `Secure` en producción (HTTPS). Se puede desactivar
    /// con `COOKIE_SECURE=false` para pruebas sobre HTTP sin TLS.
    fn cookie_secure() -> bool {
        match std::env::var("COOKIE_SECURE") {
            Ok(value) => matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            ),
            Err(_) => !cfg!(debug_assertions),
        }
    }

    fn login_error() -> Response {
        message_page(
            StatusCode::UNAUTHORIZED,
            "Credenciales inválidas",
            "El correo o la contraseña no son correctos.",
        )
    }

    fn message_page(status: StatusCode, title: &str, message: &str) -> Response {
        (
            status,
            Html(format!(
                r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{title} — RENIU</title>
</head>
<body style="font-family: system-ui, -apple-system, 'Segoe UI', sans-serif; background:#F4F6F8; display:flex; min-height:100vh; align-items:center; justify-content:center; margin:0; padding:1rem;">
  <div style="background:white; padding:2rem; border-radius:16px; border:1px solid #E8EEF4; text-align:center; max-width:420px; width:100%;">
    <span style="color:#0B3C73; font-weight:800; letter-spacing:0.05em;">RENIU</span>
    <h1 style="color:#0B3C73; margin:1rem 0 0.75rem; font-size:1.4rem;">{title}</h1>
    <p style="color:#17324D; margin-bottom:1.5rem;">{message}</p>
    <a href="/" style="color:#20A564; font-weight:600; text-decoration:none;">Volver al inicio</a>
  </div>
</body>
</html>"#
            )),
        )
            .into_response()
    }
}

#[cfg(feature = "ssr")]
mod team_cards;

#[cfg(feature = "ssr")]
async fn page_access_guard(
    axum::extract::Extension(pool): axum::extract::Extension<Option<reniu_database::DbPool>>,
    jar: axum_extra::extract::CookieJar,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let path = req.uri().path();
    let needs_admin = path == "/admin" || path.starts_with("/admin/");
    let public_app = matches!(
        path,
        "/app/login" | "/app/logout" | "/app/recuperar" | "/app/restablecer"
    );
    let needs_auth =
        needs_admin || path == "/app" || (path.starts_with("/app/") && !public_app);

    if needs_auth {
        match reniu_web::access::resolve_access(pool.as_ref(), &jar).await {
            Err(_) => return reniu_web::access::redirect_login(),
            Ok(ctx) if needs_admin && !ctx.is_admin => {
                return reniu_web::access::redirect_cotizador();
            }
            Ok(ctx) if !ctx.can_quote => {
                return (axum::http::StatusCode::FORBIDDEN, "Sin permiso").into_response();
            }
            Ok(_) => {}
        }
    }
    use axum::response::IntoResponse;
    next.run(req).await
}

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::{
        http::header,
        routing::{get, post},
        Extension, Router,
    };
    use leptos::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use reniu_web::app::App;

    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "reniu_web=info,reniu_api=info,tower_http=info".into()),
        )
        .init();

    // Cotización oficial del dólar (BCB). Se consulta al arrancar y se
    // refresca en segundo plano; si falla, el cotizador usa el último valor.
    reniu_web::exchange_rate::init().await;

    // Pool opcional: el sitio público funciona sin base de datos; el login y
    // las rutas /api quedan deshabilitados si no hay conexión.
    let pool = match std::env::var("DATABASE_URL") {
        Ok(url) => match reniu_database::create_pool(&url).await {
            Ok(pool) => {
                if let Err(error) = reniu_database::run_migrations(&pool).await {
                    tracing::error!("No se pudieron ejecutar las migraciones: {error}");
                }

                if let Err(error) = reniu_api::bootstrap::seed_admin(&pool).await {
                    tracing::error!("No se pudo sembrar el administrador: {error}");
                }

                Some(pool)
            }
            Err(error) => {
                tracing::error!("No se pudo conectar a PostgreSQL: {error}");
                None
            }
        },
        Err(_) => {
            tracing::warn!("DATABASE_URL no configurada; el login y el API quedarán deshabilitados");
            None
        }
    };

    // API embebido: mismas rutas `/api/*` y `/health`.
    let api_router = pool.as_ref().map(|pool| {
        reniu_api::build_router(reniu_api::AppState {
            db: pool.clone(),
            base_url: std::env::var("BASE_URL")
                .unwrap_or_else(|_| "https://www.reniusrl.com".to_string()),
            storage_path: std::env::var("STORAGE_PATH")
                .unwrap_or_else(|_| "./storage".to_string()),
        })
    });

    // Configuración explícita: no dependemos de variables LEPTOS_* ni de un
    // archivo Cargo.toml en el contenedor. WEB_ADDR controla el bind.
    let addr = std::env::var("WEB_ADDR")
        .or_else(|_| std::env::var("PORT").map(|port| format!("0.0.0.0:{port}")))
        .unwrap_or_else(|_| "0.0.0.0:3000".to_string())
        .parse::<std::net::SocketAddr>()
        .expect("WEB_ADDR inválido");

    let leptos_options = LeptosOptions::builder()
        .output_name("reniu")
        .site_addr(addr)
        .build();

    let routes = generate_route_list(App);

    let app = Router::new()
        // El sitio no usa wasm: servimos la hoja de estilos directamente.
        .route(
            "/pkg/reniu.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("style/main.scss"),
                )
            }),
        )
        // Logo y JS del formulario de cotización, embebidos en el binario.
        .route(
            "/img/logo-reniu.png",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "image/png"),
                        (header::CACHE_CONTROL, "public, max-age=604800"),
                    ],
                    include_bytes!("../public/img/logo-reniu.png").as_slice(),
                )
            }),
        )
        .route(
            "/js/home.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, "public, max-age=3600"),
                    ],
                    include_str!("../public/js/home.js"),
                )
            }),
        )
        .route(
            "/js/cotizador.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, "public, max-age=3600"),
                    ],
                    include_str!("../public/js/cotizador.js"),
                )
            }),
        )
        .route(
            "/js/admin_cotizador.js",
            get(|| async {
                (
                    [
                        (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
                        (header::CACHE_CONTROL, "public, max-age=3600"),
                    ],
                    include_str!("../public/js/admin_cotizador.js"),
                )
            }),
        )
        .route("/app/login", post(auth::login_action))
        .route("/app/logout", get(auth::logout_action))
        // Recuperación de contraseña (solo cuentas del equipo, lista blanca).
        .route(
            "/app/recuperar",
            get(reniu_web::password_reset::forgot_page)
                .post(reniu_web::password_reset::forgot_action),
        )
        .route(
            "/app/restablecer",
            get(reniu_web::password_reset::reset_page)
                .post(reniu_web::password_reset::reset_action),
        )
        .route("/contacto", post(auth::contact_action))
        // Cotizador técnico-comercial e inventario para admin y equipo (protegidos por page_access_guard).
        .route("/admin/cotizador", get(reniu_web::admin_cotizador::page_handler_admin))
        .route("/admin/inventario", get(reniu_web::admin_cotizador::page_handler_admin))
        .route("/app/cotizador", get(reniu_web::admin_cotizador::page_handler_sales))
        .route(
            "/api/local/session-context",
            get(reniu_web::admin_cotizador::session_context_handler),
        )
        .route(
            "/api/local/inventory",
            get(reniu_web::inventory::list_handler).post(reniu_web::inventory::upsert_handler),
        )
        .route(
            "/api/local/inventory/:id",
            axum::routing::delete(reniu_web::inventory::delete_handler),
        )
        .route(
            "/api/local/cre-tariffs",
            get(reniu_web::cre_tariffs::list_profiles_handler)
                .post(reniu_web::cre_tariffs::save_profile_handler),
        )
        .route(
            "/api/local/cre-tariffs/:id",
            axum::routing::delete(reniu_web::cre_tariffs::delete_profile_handler),
        )
        .route(
            "/api/local/exchange-rate",
            get(reniu_web::admin_cotizador::get_exchange_rate_handler),
        )
        .route(
            "/api/local/exchange-rate/refresh",
            post(reniu_web::admin_cotizador::refresh_exchange_rate_handler),
        )
        .route(
            "/api/local/admin-quote/calculate",
            post(reniu_web::admin_cotizador::calculate_admin_quote_handler),
        )
        .route(
            "/api/local/admin-quote/history",
            get(reniu_web::admin_cotizador::list_quote_history_handler),
        )
        .route(
            "/api/local/admin-quote/history/:id",
            get(reniu_web::admin_cotizador::get_quote_history_item_handler),
        )
        // Tarjetas digitales del equipo en /equipo (y alias /personal para etiquetas NFC previas).
        .route("/equipo", get(team_cards::index))
        .route("/equipo/:name", get(team_cards::card_page))
        .route("/equipo/:name/contact.vcf", get(team_cards::card_vcf))
        .route("/personal", get(team_cards::index))
        .route("/personal/:name", get(team_cards::card_page))
        .route("/personal/:name/contact.vcf", get(team_cards::card_vcf))
        .leptos_routes(&leptos_options, routes, App)
        .with_state(leptos_options)
        .layer(axum::middleware::from_fn(page_access_guard))
        .layer(Extension(pool));

    let app = match api_router {
        Some(api_router) => app.merge(api_router),
        None => app.route("/health", get(|| async { "ok" })),
    };

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("No se pudo abrir el puerto WEB_ADDR");
    tracing::info!("RENIU web server listening on http://{}", addr);

    axum::serve(listener, app.into_make_service())
        .await
        .expect("El servidor web terminó con error");
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // Client-side entry point
}
