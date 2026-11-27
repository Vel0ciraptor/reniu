# TECHNICAL_DECISIONS.md
# RENIU Solar Platform — Decisiones Técnicas

> Última actualización: 2026-11-26

---

## Arquitectura

### Monorepo Rust workspace
**Decisión:** Workspace Cargo con `resolver = "2"`, separando `apps/` y `crates/`.

**Motivo:** Permite reutilización de código, boundaries claros, compilación incremental y testing por módulo. Evita el monolito desordenado especificado en la spec.

**Alternativas evaluadas:** Múltiples repositorios (descartado por complejidad de sincronización), monolito único (descartado por spec).

---

## Stack tecnológico

| Componente | Tecnología | Motivo |
|---|---|---|
| Backend | Axum 0.7 | Framework web async moderno, composable, type-safe |
| Frontend | Leptos 0.6 SSR | Framework Rust para web con SSR e hidratación |
| Base de datos | PostgreSQL 16 | Requerimiento de spec. NUMERIC para dinero |
| ORM/Queries | SQLx 0.7 | Queries verificadas en compilación, async nativo |
| Auth contraseñas | Argon2 | Requerimiento explícito de spec |
| Excel | Calamine 0.24 | Única biblioteca Rust madura para XLSX/XLS |
| QR | qrcode + image | Generación PNG y SVG nativa en Rust |
| PDF | printpdf | Puro Rust; evaluar headless Chrome si complejidad lo requiere |
| Serialización | Serde | Estándar de facto en Rust |
| Contenedores | Docker | Requerimiento de spec |
| Despliegue | Dokploy | Requerimiento de spec |

---

## Base de datos

### Tipos monetarios
**Decisión:** Usar `NUMERIC(14,4)` para todos los importes monetarios. Nunca `FLOAT` o `REAL`.

**Motivo:** Precisión exacta para dinero. Los tipos de punto flotante tienen errores de redondeo inaceptables en contextos financieros.

### Separación employees / users
**Decisión:** `employees` y `users` son tablas separadas. Un trabajador puede existir sin cuenta de acceso.

**Motivo:** Requerimiento explícito de spec §6.5. Un perfil público no implica acceso al sistema.

### Snapshots históricos
**Decisión:** Las cotizaciones guardan un snapshot JSON de productos, precios y descuentos en el momento de creación.

**Motivo:** Requerimiento §9.7 y §11.7. Las actualizaciones de catálogo no deben afectar cotizaciones históricas.

---

## Seguridad

### Verificación de permisos en backend
**Decisión:** Todos los permisos se verifican en el backend (crate `authorization`). El frontend solo muestra/oculta elementos.

**Motivo:** Requerimiento explícito §6.6: "Los permisos deben verificarse en backend, no solamente ocultando botones en frontend."

### Cookies de sesión
**Decisión:** HttpOnly, Secure (en producción), SameSite=Lax, duración 7 días.

**Motivo:** Protección contra XSS y CSRF. HttpOnly impide acceso desde JavaScript.

---

## Motor solar

### Separación por tipo de sistema
**Decisión:** Tres módulos separados: `on_grid.rs`, `hybrid.rs`, `off_grid.rs`.

**Motivo:** Cada tecnología tiene su propio conjunto de variables, fórmulas y validaciones. Mezclarlas sería fuente de bugs.

### Resultados auditables
**Decisión:** Todos los resultados incluyen los inputs completos, variables intermedias y la versión del motor.

**Motivo:** Requerimiento §13.6: "Los resultados deben ser reproducibles, auditables y verificables por ingeniería."

### No asumir compatibilidad
**Decisión:** Si falta una especificación técnica, el resultado se marca como "pendiente de validación", no como compatible.

**Motivo:** Requerimiento §14.4: "Si una especificación necesaria no existe, marcar el resultado como pendiente de validación, no asumir compatibilidad."

---

## PDF

### Evaluación pendiente: printpdf vs headless Chrome
**Estado:** A evaluar en Fase 11.

**printpdf:**
- ✅ Puro Rust, sin dependencias externas
- ❌ Capacidades limitadas para tablas complejas y gráficos

**HTML→Chrome headless:**
- ✅ Calidad de impresión excelente
- ✅ Soporte completo de CSS, tablas, gráficos
- ❌ Requiere Chrome instalado en el servidor
- ⚠️ La app y lógica permanecen en Rust; Chrome solo renderiza HTML generado por Rust

**Decisión preliminar:** Evaluar printpdf para documentos simples; Chrome headless si la calidad no es suficiente para los informes de 21 secciones.

---

## Cambios de arquitectura
_(Registrar aquí cualquier cambio posterior a la decisión inicial)_

