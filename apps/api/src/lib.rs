// RENIU Solar Platform — API library
// Expone el router completo para montarlo desde el binario API o desde la web.

pub mod bootstrap;
pub mod handlers;
pub mod routes;
pub mod state;

pub use state::AppState;

use axum::{
    http::{HeaderValue, Method},
    middleware,
    routing::{get, post, put},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

/// Construye el router del API con su estado ya aplicado.
///
/// Se usa tanto desde `reniu-api` como desde `reniu-web`, de modo que un solo
/// contenedor puede servir la web y las rutas `/api/*`.
pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(Any)
        .allow_origin(
            std::env::var("ALLOWED_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:3000".to_string())
                .parse::<HeaderValue>()
                .unwrap_or(HeaderValue::from_static("http://localhost:3000")),
        );

    // Rutas protegidas (requieren sesión válida)
    let protected_routes = Router::new()
        // Trabajadores
        .route(
            "/api/employees",
            get(handlers::employees::list_employees).post(handlers::employees::create_employee),
        )
        .route(
            "/api/employees/:id",
            get(handlers::employees::get_employee).put(handlers::employees::update_employee),
        )
        .route(
            "/api/employees/:id/publish",
            post(handlers::employees::publish_employee),
        )
        .route(
            "/api/employees/:id/deactivate",
            post(handlers::employees::deactivate_employee),
        )
        // Catálogo e Importación Excel
        .route(
            "/api/categories",
            get(handlers::catalog::list_categories),
        )
        .route(
            "/api/products",
            get(handlers::catalog::list_products).post(handlers::catalog::create_product),
        )
        .route(
            "/api/products/:id",
            get(handlers::catalog::get_product).put(handlers::catalog::update_product),
        )
        .route(
            "/api/admin/pricing/history",
            get(handlers::catalog::price_history),
        )
        .route(
            "/api/admin/catalog/versions",
            get(handlers::catalog::catalog_versions),
        )
        .route(
            "/api/admin/imports/upload",
            post(handlers::catalog::upload_excel_import),
        )
        .route(
            "/api/admin/imports/:id/validate",
            post(handlers::catalog::validate_excel_import),
        )
        .route(
            "/api/admin/imports/:id/confirm",
            post(handlers::catalog::confirm_excel_import),
        )
        // Clientes y Proyectos
        .route(
            "/api/clients",
            get(handlers::clients_projects::list_clients)
                .post(handlers::clients_projects::create_client),
        )
        .route(
            "/api/projects",
            post(handlers::clients_projects::create_project),
        )
        .route(
            "/api/projects/:id/bills",
            post(handlers::clients_projects::add_energy_bill),
        )
        .route(
            "/api/projects/:id/loads",
            post(handlers::clients_projects::add_electrical_load),
        )
        // Motor Solar y Validación Técnica
        .route(
            "/api/solar/on-grid/calculate",
            post(handlers::solar::calculate_on_grid),
        )
        .route(
            "/api/solar/hybrid/calculate",
            post(handlers::solar::calculate_hybrid),
        )
        .route(
            "/api/solar/off-grid/calculate",
            post(handlers::solar::calculate_off_grid),
        )
        .route(
            "/api/solar/validate",
            post(handlers::solar::validate_solar_system),
        )
        .route(
            "/api/solar/calculations/:id/approve",
            post(handlers::solar::post_approve_calculation),
        )
        // Mano de obra, Precios, Descuentos, Cotizaciones, Finanzas, Documentos
        .route(
            "/api/admin/pricing/margin",
            post(handlers::operations::calculate_margin),
        )
        .route(
            "/api/admin/labor-rates",
            get(handlers::operations::get_labor_rates),
        )
        .route(
            "/api/admin/labor-rates/:id",
            put(handlers::operations::put_labor_rate),
        )
        .route(
            "/api/projects/labor/calculate",
            post(handlers::operations::calculate_project_labor),
        )
        .route(
            "/api/admin/discounts",
            get(handlers::operations::list_discounts),
        )
        .route(
            "/api/quotations/discounts/apply",
            post(handlers::operations::apply_quotation_discounts),
        )
        .route(
            "/api/quotations",
            get(handlers::operations::list_quotations)
                .post(handlers::operations::post_quotation),
        )
        .route(
            "/api/quotations/:id/approve",
            post(handlers::operations::post_approve_quotation),
        )
        .route(
            "/api/financial/simulate",
            post(handlers::operations::simulate_financial),
        )
        .route(
            "/api/quotations/documents/generate",
            post(handlers::operations::generate_quotation_pdf),
        )
        // Administración & Auditoría
        .route(
            "/api/admin/dashboard",
            get(handlers::admin::dashboard_metrics),
        )
        .route("/api/admin/audit", get(handlers::admin::get_audit_logs))
        .route(
            "/api/admin/settings",
            put(handlers::admin::update_company_setting),
        )
        .route(
            "/api/admin/contacts",
            get(handlers::admin::get_contact_requests),
        )
        .route("/api/admin/users", post(handlers::admin::create_user))
        .route_layer(middleware::from_fn_with_state(
            state.db.clone(),
            reniu_authentication::middleware::require_auth,
        ));

    // Router principal (públicas + protegidas)
    Router::new()
        .route("/health", get(handlers::health::health_check))
        // Auth
        .route("/api/auth/login", post(handlers::auth::login))
        .route("/api/auth/logout", post(handlers::auth::logout))
        .route("/api/auth/me", get(handlers::auth::me))
        // Sitios y perfiles públicos
        .route("/api/public/team", get(handlers::employees::list_team))
        .route(
            "/api/public/employees/:slug",
            get(handlers::employees::get_public_profile),
        )
        .route(
            "/api/public/employees/:slug/contact.vcf",
            get(handlers::employees::download_vcf),
        )
        .route(
            "/api/public/employees/:slug/share",
            get(handlers::employees::get_share_metadata),
        )
        .route(
            "/api/public/employees/:slug/qr.png",
            get(handlers::employees::get_qr_png),
        )
        .route(
            "/api/public/employees/:slug/qr.svg",
            get(handlers::employees::get_qr_svg),
        )
        .route(
            "/api/public/company",
            get(handlers::company::get_company_info),
        )
        .route("/api/public/services", get(handlers::company::get_services))
        .route("/api/public/projects", get(handlers::company::get_projects))
        .route(
            "/api/public/contact",
            post(handlers::company::submit_contact),
        )
        .merge(protected_routes)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
