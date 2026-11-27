# IMPLEMENTATION_STATUS.md
# RENIU Solar Platform — Estado de Implementación

> Última actualización: 2026-11-26

---

## Resumen General

Workspace Rust modular de 20 paquetes (`apps/api`, `apps/web` + 18 `crates/`) compilando limpio (`cargo test --workspace` pasando al 100%).

---

## Estado por Fases

### Fase 1 — Fundación (Base operativa compilada)
- [x] Workspace Rust (`Cargo.toml`, `resolver = "2"`)
- [x] `crates/core`: `ReniuError`, `TypedId`, `Pagination`, `ApiResponse`, constantes RENIU
- [x] `crates/database`: pool PostgreSQL SQLx (`create_pool`, `run_migrations`)
- [x] `crates/authentication`: Argon2id (`hash_password`, `verify_password`), sesiones DB, cookies HttpOnly/SameSite, middleware `require_auth`
- [x] `crates/authorization`: RBAC (`Admin`, `Gerencia`, `Ingeniero`, `Vendedor`), 22 permisos granulares verificados en backend (`require_permission`)
- [x] `crates/audit`: registro inmutable `audit_logs` y consulta paginada
- [x] 6 archivos de migraciones SQLx en `migrations/`
- [x] `apps/api`: servidor Axum con CORS, tracing, `/health`, rutas públicas y rutas protegidas
- [ ] Pendiente: levantar PostgreSQL en entorno local/VPS y ejecutar migraciones
- [x] Seed idempotente del Admin vía `ADMIN_EMAIL`/`ADMIN_PASSWORD` (`apps/api/src/bootstrap.rs`)
- [x] Migración `0007`: permisos base por rol (Gerencia, Ingeniero, Vendedor)

### Fase 2 — Identidad institucional
- [x] `crates/website`: gestión de `company_settings` y consulta de `contact_requests`
- [x] `apps/web`: Leptos SSR con rutas `/`, `/nosotros`, `/servicios`, `/soluciones-solares`, `/proyectos`, `/contacto`, `/cotizador`, `/app`, `/app/login`, `/admin`
- [x] CSS institucional con paleta RENIU (`#0B3C73`, `#20A564`, `#FFFFFF`, `#F4F6F8`, `#E8EEF4`, `#17324D`) y botón flotante WhatsApp
- [x] Endpoints: `GET /api/public/company`, `GET /api/public/services`, `GET /api/public/projects`, `POST /api/public/contact`, `PUT /api/admin/settings`
- [ ] Pendiente: hidratación interactiva WASM para formularios dinámicos y CMS visual en `/admin`

### Fase 3 — Trabajadores y perfiles digitales
- [x] `crates/employees`: CRUD trabajadores, slugs únicos, visibilidad granular (`phone_public`, `email_public`, `whatsapp_public`, `linkedin_public`), estados (`draft`, `published`, `hidden`, `deactivated`)
- [x] `crates/employees/vcf`: generación dinámica vCard 3.0 UTF-8 (`text/vcard`) filtrando campos privados
- [x] `crates/employees/qr`: generación QR PNG y SVG
- [x] `crates/public_profiles`: metadatos de compartición
- [x] Endpoints públicos y protegidos en `/api/public/team`, `/api/public/employees/:slug`, `.vcf`, `/qr.png`, `/qr.svg`, `/share`, `/api/employees/*`
- [x] Vista mobile-first `/equipo/:slug` con botón `GUARDAR CONTACTO (.vcf)` y QR
- [ ] Pendiente: subida de fotografías de trabajadores (multipart upload) y tabla CRUD completa en `/admin/trabajadores`

### Fase 4 — Catálogo e importación Excel
- [x] `crates/catalog`: CRUD productos, categorías, historial automático de precios (`product_price_history`), versiones (`catalog_versions`), ocultamiento de `cost_price` en `ProductCommercialView`
- [x] `crates/excel_import`: lectura XLSX/XLS/CSV con `calamine`, inspección de hojas, mapeo de columnas, validación de filas y SKUs duplicados, detección de nuevos/modificados, confirmación transaccional
- [x] Endpoints: `/api/categories`, `/api/products`, `/api/admin/pricing/history`, `/api/admin/catalog/versions`, `/api/admin/imports/upload`, `/validate`, `/confirm`
- [ ] Pendiente: UI administrativa de mapeo paso a paso en Leptos

### Fase 5 — Clientes y proyectos
- [x] Migraciones y handlers REST para `clients`, `projects`, `energy_bills`, `electrical_loads` (con cálculo automático kWh día/mes)
- [ ] Pendiente: carga de fotografías/PDF de facturas y UI multipaso

### Fase 6 — Motor de dimensionamiento fotovoltaico
- [x] `crates/solar_engine`: motores separados `on_grid`, `hybrid`, `off_grid` y `compatibility`
- [x] `crates/engineering`: validación de especificaciones faltantes (`needs_review` sin asumir compatibilidad), versionado en `solar_calculations`, bloqueo de aprobación si existen incompatibilidades
- [x] Endpoints: `/api/solar/on-grid/calculate`, `/hybrid/calculate`, `/off-grid/calculate`, `/validate`, `/calculations/:id/approve`
- [ ] Pendiente: carga de tabla `solar_resource_data` con datos reales de Bolivia

### Fase 7 — Precios y mano de obra
- [x] `crates/pricing`: cálculo de utilidad, margen sobre venta vs markup sobre costo (`NUMERIC`/Decimal), costos adicionales
- [x] `crates/labor`: separación de 4 superficies (§12.6), tarifa USD/m², factor de dificultad, ajuste manual con motivo obligatorio, recargos sin duplicación
- [x] Endpoints: `/api/admin/labor-rates`, `/api/projects/labor/calculate`, `/api/admin/pricing/margin`

### Fase 8 — Descuentos y promociones
- [x] `crates/discounts`: 8 tipos de descuento, niveles `automatic`/`authorized`/`special`, validación de vigencia, límites máximos, anti-duplicación, anti-precio negativo, snapshots
- [x] Endpoints: `/api/admin/discounts`, `/api/quotations/discounts/apply`

### Fase 9 — Cotizador
- [x] `crates/quotations`: creación transaccional con `items_snapshot`, `discounts_snapshot`, versionado automático (`RENIU-*-V1`), `QuotationItemCommercial` sin costos internos, aprobación por rol
- [x] Endpoints: `/api/quotations`, `/api/quotations/:id/approve`
- [ ] Pendiente: interfaz interactiva de 12 pasos en `apps/web` conectada al API

### Fase 10 — Análisis financiero
- [x] `crates/financial`: cálculo de ahorro (autoconsumo + excedentes + compra de red), degradación, reposición de baterías, flujo de caja anual, retorno simple, ROI, VAN (`npv_van_usd`), TIR (`irr_tir_pct`) y 3 escenarios (`Conservative`, `Expected`, `Optimistic`)
- [x] Endpoint: `POST /api/financial/simulate`

### Fase 11 — Documentos PDF
- [x] `crates/documents`: generación PDF pura en Rust con `printpdf` (`generate_pdf_bytes`) y renderizado HTML de las 21 secciones (`render_full_report_html`), sin exponer costos internos
- [x] Endpoint: `POST /api/quotations/documents/generate`

### Fase 12 — Producción
- [x] `Dockerfile` multi-stage y `docker-compose.yml` con PostgreSQL 16 + API + healthchecks
- [ ] Pendiente: despliegue en VPS con Dokploy, HTTPS, backups automatizados de PostgreSQL y pruebas de integración contra BD real

---

## Pruebas ejecutadas (`cargo test --workspace`)
- `reniu-authentication`: hash y verificación Argon2id
- `reniu-employees`: vCard filtrando campos privados, generación QR PNG y SVG
- `reniu-solar-engine`: dimensionamiento On-Grid, Híbrido, Off-Grid y bloqueo de strings con sobretensión
- `reniu-engineering`: bloqueo de aprobación cuando faltan especificaciones técnicas
- `reniu-pricing`: diferenciación exacta entre margen sobre venta y markup sobre costo
- `reniu-labor`: cálculo por m², factor de dificultad y recargos sin duplicados
- `reniu-discounts`: bloqueo de descuento especial sin aprobación gerencial, anti-duplicación y límite de precio no negativo
- `reniu-financial`: VAN, TIR y retorno simple
- `reniu-documents`: generación de PDF válido (`%PDF-`)
