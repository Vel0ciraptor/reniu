// RENIU Solar Platform — App component, layout institucional, perfiles digitales, cotizador y admin

use leptos::*;
use leptos_meta::*;
use leptos_router::*;

use crate::cotizador::CotizadorSection;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="reniu-styles" href="/pkg/reniu.css"/>
        <Title text="RENIU — Soluciones Solares"/>
        <Meta charset="utf-8"/>
        <Meta name="viewport" content="width=device-width, initial-scale=1.0"/>
        <Meta name="description" content="RENIU - Empresa especializada en sistemas de energía solar fotovoltaica en Bolivia"/>

        <Router>
            <Navbar/>
            <main>
                <Routes>
                    <Route path="/" view=HomePage/>
                    <Route path="/nosotros" view=NosotrosPage/>
                    <Route path="/servicios" view=ServiciosPage/>
                    <Route path="/soluciones-solares" view=SolucionesPage/>
                    <Route path="/proyectos" view=ProyectosPage/>
                    <Route path="/cotizador" view=CotizadorPage/>
                    <Route path="/contacto" view=ContactoPage/>
                    <Route path="/equipo" view=EquipoPage/>
                    <Route path="/equipo/:slug" view=PerfilPage/>
                    <Route path="/app" view=PrivateAppPage/>
                    <Route path="/app/login" view=LoginPage/>
                    <Route path="/admin" view=AdminPage/>
                    <Route path="/admin/trabajadores" view=AdminEmployeesPage/>
                    <Route path="/*any" view=NotFoundPage/>
                </Routes>
            </main>
            <Footer/>
            <WhatsAppFloat/>
        </Router>
    }
}

#[component]
fn Navbar() -> impl IntoView {
    view! {
        <header class="navbar">
            <div class="navbar-inner">
                <a href="/" class="brand-logo">
                    <span class="brand-dot"></span>
                    <span>"RENIU"</span>
                </a>
                <nav class="nav-links">
                    <a href="/">"Inicio"</a>
                    <a href="/nosotros">"Nosotros"</a>
                    <a href="/servicios">"Servicios"</a>
                    <a href="/soluciones-solares">"Soluciones"</a>
                    <a href="/proyectos">"Proyectos"</a>
                    <a href="/equipo">"Nuestro Equipo"</a>
                    <a href="/contacto">"Contacto"</a>
                    <a href="/#cotizador" class="btn-green">"Cotizar"</a>
                    <a href="/app/login" style="font-size: 0.85rem; opacity: 0.75;">"Acceso"</a>
                </nav>
            </div>
        </header>
    }
}

#[component]
fn Footer() -> impl IntoView {
    view! {
        <footer class="footer">
            <div class="footer-grid">
                <div>
                    <h3 style="margin-bottom: 0.75rem;">"RENIU"</h3>
                    <p style="opacity: 0.85; font-size: 0.92rem;">
                        "Ingeniería y soluciones energéticas mediante sistemas solares fotovoltaicos en Bolivia."
                    </p>
                </div>
                <div>
                    <h4 style="margin-bottom: 0.75rem;">"Navegación"</h4>
                    <ul style="list-style: none; display: grid; gap: 0.35rem; font-size: 0.9rem; opacity: 0.9;">
                        <li><a href="/nosotros">"Nosotros"</a></li>
                        <li><a href="/servicios">"Servicios"</a></li>
                        <li><a href="/soluciones-solares">"Soluciones solares"</a></li>
                        <li><a href="/equipo">"Nuestro equipo"</a></li>
                    </ul>
                </div>
                <div>
                    <h4 style="margin-bottom: 0.75rem;">"Contacto"</h4>
                    <p style="font-size: 0.9rem; opacity: 0.9;">"Teléfono: +591 76382164"</p>
                    <p style="font-size: 0.9rem; opacity: 0.9;">"Correo: ozabala@reniusrl.com"</p>
                    <p style="font-size: 0.9rem; opacity: 0.9;">"Dirección: Calle Monseñor Salvatierra 135"</p>
                </div>
            </div>
        </footer>
    }
}

#[component]
fn WhatsAppFloat() -> impl IntoView {
    view! {
        <a
            class="wa-float"
            href="https://wa.me/59176382164?text=Hola%2C%20quisiera%20recibir%20informaci%C3%B3n%20sobre%20las%20soluciones%20solares%20de%20RENIU."
            target="_blank"
            rel="noopener noreferrer"
        >
            "WhatsApp RENIU"
        </a>
    }
}

// ─── Páginas públicas ─────────────────────────────────────────────────────────

#[component]
fn HomePage() -> impl IntoView {
    view! {
        <div class="page-home">
            <HeroSection/>
            <CotizadorSection/>
            <ServicesSection/>
            <SolucionesSection/>
            <ProyectosSection/>
            <EquipoSection/>
            <ContactSection/>
        </div>
    }
}

#[component]
fn HeroSection() -> impl IntoView {
    view! {
        <section style="background-color: #0B3C73; color: white; padding: 5rem 1.5rem; text-align: center;">
            <div class="container">
                <h1 style="font-size: 2.5rem; font-weight: 700; margin-bottom: 1rem;">
                    "Soluciones de Energía Solar Fotovoltaica"
                </h1>
                <p style="font-size: 1.15rem; margin-bottom: 2rem; opacity: 0.92; max-width: 720px; margin-left: auto; margin-right: auto;">
                    "Ingeniería, dimensionamiento técnico e instalación de sistemas On-Grid, Híbridos y Off-Grid para hogares, comercios e industrias en Bolivia."
                </p>
                <div style="display: flex; gap: 1rem; justify-content: center; flex-wrap: wrap;">
                    <a href="#cotizador" class="btn-green">"Cotizar ahora"</a>
                    <a href="https://wa.me/59176382164?text=Hola%2C%20quisiera%20recibir%20informaci%C3%B3n%20sobre%20las%20soluciones%20solares%20de%20RENIU."
                        target="_blank"
                        style="background-color: #FFFFFF; color: #0B3C73; padding: 0.75rem 1.5rem; border-radius: 8px; text-decoration: none; font-weight: 600;">
                        "Contactar por WhatsApp"
                    </a>
                </div>
            </div>
        </section>
    }
}

#[component]
fn ServicesSection() -> impl IntoView {
    view! {
        <section style="padding: 4rem 1.5rem; background-color: #F4F6F8;">
            <div class="container">
                <h2 style="text-align: center; color: #0B3C73; margin-bottom: 2rem;">"Nuestros Servicios"</h2>
                <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 1.5rem;">
                    <ServiceCard title="Ingeniería fotovoltaica" desc="Diseño y dimensionamiento técnico respaldado por memoria de cálculo."/>
                    <ServiceCard title="Sistemas On-Grid" desc="Conexión a la red eléctrica para optimizar el consumo diurno."/>
                    <ServiceCard title="Sistemas Híbridos" desc="Energía solar con respaldo en baterías para cargas críticas."/>
                    <ServiceCard title="Sistemas Off-Grid" desc="Autonomía energética completa para ubicaciones sin red."/>
                    <ServiceCard title="Instalaciones comerciales" desc="Soluciones diseñadas para empresas y oficinas."/>
                    <ServiceCard title="Instalaciones industriales" desc="Proyectos de mayor capacidad y análisis de demanda."/>
                </div>
            </div>
        </section>
    }
}

#[component]
fn ServiceCard(title: &'static str, desc: &'static str) -> impl IntoView {
    view! {
        <div style="background: white; border-radius: 12px; padding: 1.5rem; border: 1px solid #E8EEF4;">
            <div style="width: 44px; height: 44px; background-color: #20A564; border-radius: 8px; margin-bottom: 1rem; display: flex; align-items: center; justify-content: center; color: white; font-size: 1.25rem;">
                {"☀"}
            </div>
            <h3 style="color: #0B3C73; margin-bottom: 0.5rem;">{title}</h3>
            <p style="color: #17324D; opacity: 0.85; font-size: 0.95rem;">{desc}</p>
        </div>
    }
}

#[component]
fn SolucionesSection() -> impl IntoView {
    view! {
        <section style="padding: 4rem 1.5rem; background-color: white;">
            <div class="container" style="text-align: center;">
                <h2 style="color: #0B3C73; margin-bottom: 1rem;">"Soluciones Solares"</h2>
                <p style="color: #17324D; margin-bottom: 1.5rem;">
                    "Compare sistemas On-Grid, Híbridos y Off-Grid según su red eléctrica, presupuesto y necesidades de respaldo."
                </p>
                <a href="/soluciones-solares" style="color: #20A564; font-weight: 600; text-decoration: none;">
                    "Explorar tecnologías →"
                </a>
            </div>
        </section>
    }
}

#[component]
fn ProyectosSection() -> impl IntoView {
    view! {
        <section style="padding: 4rem 1.5rem; background-color: #F4F6F8;">
            <div class="container" style="text-align: center;">
                <h2 style="color: #0B3C73; margin-bottom: 1rem;">"Proyectos Destacados"</h2>
                <p style="color: #17324D; margin-bottom: 1.25rem;">"Galería administrable de instalaciones reales ejecutadas por RENIU."</p>
                <a href="/proyectos" style="color: #20A564; font-weight: 600; text-decoration: none;">"Ver proyectos →"</a>
            </div>
        </section>
    }
}

#[component]
fn EquipoSection() -> impl IntoView {
    view! {
        <section style="padding: 4rem 1.5rem; background-color: white;">
            <div class="container" style="text-align: center;">
                <h2 style="color: #0B3C73; margin-bottom: 1rem;">"Nuestro Equipo"</h2>
                <p style="color: #17324D; margin-bottom: 1.25rem;">"Conozca a nuestros ingenieros y asesores con tarjetas de contacto digitales."</p>
                <a href="/equipo" style="color: #20A564; font-weight: 600; text-decoration: none;">"Ver directorio del equipo →"</a>
            </div>
        </section>
    }
}

#[component]
fn ContactSection() -> impl IntoView {
    view! {
        <section style="padding: 4rem 1.5rem; background-color: #0B3C73; color: white; text-align: center;">
            <h2 style="margin-bottom: 1rem;">"¿Necesita asesoramiento técnico?"</h2>
            <p style="opacity: 0.9; margin-bottom: 2rem;">"Teléfono: +591 76382164 | ozabala@reniusrl.com"</p>
            <a href="/contacto" class="btn-green">"Ir al formulario de contacto"</a>
        </section>
    }
}

#[component]
fn NosotrosPage() -> impl IntoView {
    view! {
        <div class="container" style="padding: 4rem 1.5rem; max-width: 850px;">
            <h1 style="color: #0B3C73; margin-bottom: 1.5rem;">"Nosotros"</h1>
            <p style="margin-bottom: 1rem;">
                "RENIU es una empresa especializada en soluciones energéticas mediante paneles solares fotovoltaicos en Bolivia."
            </p>
            <div style="display: grid; gap: 1.25rem; margin-top: 2rem;">
                <div style="padding: 1.5rem; background: #F4F6F8; border-radius: 12px; border-left: 4px solid #0B3C73;">
                    <h2 style="color: #0B3C73; margin-bottom: 0.5rem;">"Misión"</h2>
                    <p>"Brindar soluciones solares confiables, técnicamente respaldadas y transparentes para cada cliente."</p>
                </div>
                <div style="padding: 1.5rem; background: #F4F6F8; border-radius: 12px; border-left: 4px solid #20A564;">
                    <h2 style="color: #0B3C73; margin-bottom: 0.5rem;">"Visión"</h2>
                    <p>"Consolidarnos como referente en ingeniería fotovoltaica y eficiencia energética en Bolivia."</p>
                </div>
            </div>
        </div>
    }
}

#[component]
fn ServiciosPage() -> impl IntoView {
    view! {
        <div style="padding: 3rem 1.5rem;">
            <div class="container">
                <h1 style="color: #0B3C73; text-align: center; margin-bottom: 1.5rem;">"Servicios RENIU"</h1>
            </div>
            <ServicesSection/>
        </div>
    }
}

#[component]
fn SolucionesPage() -> impl IntoView {
    view! {
        <div class="container" style="padding: 4rem 1.5rem; max-width: 960px;">
            <h1 style="color: #0B3C73; margin-bottom: 2rem;">"Soluciones Solares"</h1>
            <div style="display: grid; gap: 1.5rem;">
                <div style="padding: 1.5rem; border-left: 4px solid #20A564; background: #F4F6F8; border-radius: 0 12px 12px 0;">
                    <h2 style="color: #0B3C73;">"Sistema On-Grid (Conectado a red)"</h2>
                    <p>"Ideal para reducir el consumo de energía de red durante horas de sol en viviendas, comercios e industrias."</p>
                </div>
                <div style="padding: 1.5rem; border-left: 4px solid #20A564; background: #F4F6F8; border-radius: 0 12px 12px 0;">
                    <h2 style="color: #0B3C73;">"Sistema Híbrido (Red + Baterías)"</h2>
                    <p>"Combina ahorro en red eléctrica con respaldo automático en baterías para cargas críticas ante cortes."</p>
                </div>
                <div style="padding: 1.5rem; border-left: 4px solid #20A564; background: #F4F6F8; border-radius: 0 12px 12px 0;">
                    <h2 style="color: #0B3C73;">"Sistema Off-Grid (Aislado)"</h2>
                    <p>"Autonomía total mediante paneles solares, controladores MPPT y banco de baterías para zonas sin red."</p>
                </div>
            </div>
        </div>
    }
}

#[component]
fn ProyectosPage() -> impl IntoView {
    view! {
        <div class="container" style="padding: 4rem 1.5rem;">
            <h1 style="color: #0B3C73; text-align: center; margin-bottom: 1.5rem;">"Proyectos"</h1>
            <p style="text-align: center;">"Los proyectos publicados desde administración (`/api/public/projects`) se listan aquí."</p>
        </div>
    }
}

#[component]
fn ContactoPage() -> impl IntoView {
    view! {
        <div class="container" style="padding: 4rem 1.5rem; max-width: 640px;">
            <h1 style="color: #0B3C73; margin-bottom: 1.5rem;">"Contacto Institucional"</h1>
            <div style="margin-bottom: 2rem; padding: 1.5rem; background: #F4F6F8; border-radius: 12px; border: 1px solid #E8EEF4;">
                <p><strong>"Teléfono: "</strong>"+591 76382164"</p>
                <p><strong>"Correo: "</strong>"ozabala@reniusrl.com"</p>
                <p><strong>"Dirección: "</strong>"Calle Monseñor Salvatierra 135"</p>
                <p><strong>"Web: "</strong>"https://www.reniusrl.com"</p>
            </div>
            <form action="/contacto" method="post" style="display: grid; gap: 1rem;">
                <input type="text" name="full_name" placeholder="Nombre completo *" required style="padding: 0.75rem; border: 1px solid #E8EEF4; border-radius: 8px;"/>
                <input type="tel" name="phone" placeholder="Teléfono *" required style="padding: 0.75rem; border: 1px solid #E8EEF4; border-radius: 8px;"/>
                <input type="email" name="email" placeholder="Correo electrónico (opcional)" style="padding: 0.75rem; border: 1px solid #E8EEF4; border-radius: 8px;"/>
                <select name="project_type" style="padding: 0.75rem; border: 1px solid #E8EEF4; border-radius: 8px;">
                    <option value="residencial">"Residencial"</option>
                    <option value="comercial">"Comercial"</option>
                    <option value="industrial">"Industrial"</option>
                    <option value="off_grid">"Off-Grid / Rural"</option>
                </select>
                <textarea name="message" rows="4" placeholder="Cuéntenos sobre su proyecto *" required style="padding: 0.75rem; border: 1px solid #E8EEF4; border-radius: 8px;"></textarea>
                <label style="display: flex; gap: 0.5rem; align-items: center; font-size: 0.9rem;">
                    <input type="checkbox" name="privacy_accepted" required/>
                    <span>"Acepto la política de privacidad de RENIU"</span>
                </label>
                <button type="submit" class="btn-primary">"Enviar solicitud"</button>
            </form>
        </div>
    }
}

#[component]
fn EquipoPage() -> impl IntoView {
    view! {
        <div class="container" style="padding: 4rem 1.5rem;">
            <h1 style="color: #0B3C73; text-align: center; margin-bottom: 1rem;">"Nuestro Equipo"</h1>
            <p style="text-align: center; margin-bottom: 2rem;">"Directorio público de profesionales RENIU (`/api/public/team`)."</p>
        </div>
    }
}

/// Perfil digital individual mobile-first (/equipo/:slug)
/// Incluye botón obligatorio GUARDAR CONTACTO (.vcf), QR y compartir perfil
#[component]
fn PerfilPage() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.with(|p| p.get("slug").cloned().unwrap_or_default());

    view! {
        <div class="container" style="padding: 1.5rem 1rem;">
            <div class="profile-card">
                <div style="margin-bottom: 1rem;">
                    <span style="color: #0B3C73; font-weight: 800; letter-spacing: 0.05em;">"RENIU"</span>
                </div>
                <div style="width: 108px; height: 108px; border-radius: 50%; background: #E8EEF4; margin: 0 auto 1rem; display: flex; align-items: center; justify-content: center; font-size: 2.5rem; border: 3px solid #20A564;">
                    {"👤"}
                </div>
                <h1 style="color: #0B3C73; font-size: 1.45rem;">{move || slug()}</h1>
                <p style="color: #20A564; font-weight: 600; margin-bottom: 1rem;">"Tarjeta Digital Corporativa"</p>

                <div class="profile-actions">
                    <a
                        href=move || format!("/api/public/employees/{}/contact.vcf", slug())
                        class="btn-green"
                        download=""
                    >
                        "GUARDAR CONTACTO (.vcf)"
                    </a>
                    <a
                        href=move || format!("/api/public/employees/{}/qr.png", slug())
                        class="btn-primary"
                        target="_blank"
                    >
                        "Ver / Descargar Código QR"
                    </a>
                </div>
            </div>
        </div>
    }
}

#[component]
fn CotizadorPage() -> impl IntoView {
    view! {
        <div class="container" style="padding: 3rem 1.5rem 0; max-width: 900px;">
            <span class="quote-kicker">"COTIZADOR SOLAR"</span>
            <h1 style="color: #0B3C73; margin-bottom: 1rem;">"Cotizador Solar Profesional"</h1>
            <p style="margin-bottom: 1.5rem;">
                "Dimensionamiento preliminar On-Grid, Híbrido y Off-Grid con el motor de cálculo RENIU. "
                "El flujo completo de 12 pasos, con selección de equipos del catálogo y documentos PDF, "
                "está disponible para usuarios autorizados."
            </p>
        </div>
        <CotizadorSection action="/cotizador#cotizador"/>
    }
}

#[component]
fn PrivateAppPage() -> impl IntoView {
    view! {
        <div class="container" style="padding: 4rem 1.5rem;">
            <h1 style="color: #0B3C73; margin-bottom: 1rem;">"Área Privada RENIU"</h1>
            <p>"Acceso a proyectos, clientes, cotizador solar y aprobaciones según permisos."</p>
            <p style="margin-top: 1.5rem;">
                <a href="/app/logout" style="color: #20A564; font-weight: 600; text-decoration: none;">
                    "Cerrar sesión"
                </a>
            </p>
        </div>
    }
}

#[component]
fn AdminPage() -> impl IntoView {
    view! {
        <div class="container" style="padding: 4rem 1.5rem;">
            <h1 style="color: #0B3C73; margin-bottom: 1.5rem;">"Panel Administrativo Central"</h1>
            <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1rem;">
                <a href="/admin/trabajadores" style="padding: 1.25rem; background: #F4F6F8; border-radius: 10px; text-decoration: none; border: 1px solid #E8EEF4;">
                    <strong style="color: #0B3C73;">"Trabajadores y Perfiles"</strong>
                </a>
                <div style="padding: 1.25rem; background: #F4F6F8; border-radius: 10px; border: 1px solid #E8EEF4;">
                    <strong style="color: #0B3C73;">"Catálogo e Importación Excel"</strong>
                </div>
                <div style="padding: 1.25rem; background: #F4F6F8; border-radius: 10px; border: 1px solid #E8EEF4;">
                    <strong style="color: #0B3C73;">"Precios, Mano de Obra y Descuentos"</strong>
                </div>
                <div style="padding: 1.25rem; background: #F4F6F8; border-radius: 10px; border: 1px solid #E8EEF4;">
                    <strong style="color: #0B3C73;">"Auditoría del Sistema"</strong>
                </div>
            </div>
        </div>
    }
}

#[component]
fn AdminEmployeesPage() -> impl IntoView {
    view! {
        <div class="container" style="padding: 4rem 1.5rem;">
            <h1 style="color: #0B3C73; margin-bottom: 1rem;">"Administración de Trabajadores"</h1>
            <p>"Gestión de perfiles digitales, slugs, visibilidad de campos, vCard y QR (`/api/employees`)."</p>
        </div>
    }
}

#[component]
fn LoginPage() -> impl IntoView {
    view! {
        <div style="min-height: 75vh; display: flex; align-items: center; justify-content: center; background: #F4F6F8; padding: 2rem 1rem;">
            <div style="background: white; padding: 2rem; border-radius: 16px; width: 100%; max-width: 400px; border: 1px solid #E8EEF4;">
                <div style="text-align: center; margin-bottom: 1.5rem;">
                    <span style="color: #0B3C73; font-weight: 800; font-size: 1.5rem;">"RENIU"</span>
                    <p style="color: #17324D; margin-top: 0.35rem;">"Acceso al sistema"</p>
                </div>
                <form action="/app/login" method="post">
                    <div style="margin-bottom: 1rem;">
                        <label style="display: block; margin-bottom: 0.4rem;">"Correo electrónico"</label>
                        <input type="email" name="email" required placeholder="correo@reniusrl.com"
                            style="width: 100%; padding: 0.75rem; border: 1px solid #E8EEF4; border-radius: 8px;"/>
                    </div>
                    <div style="margin-bottom: 1.5rem;">
                        <label style="display: block; margin-bottom: 0.4rem;">"Contraseña"</label>
                        <input type="password" name="password" required
                            style="width: 100%; padding: 0.75rem; border: 1px solid #E8EEF4; border-radius: 8px;"/>
                    </div>
                    <button type="submit" class="btn-primary" style="width: 100%;">"Iniciar sesión"</button>
                </form>
            </div>
        </div>
    }
}

#[component]
fn NotFoundPage() -> impl IntoView {
    view! {
        <div style="text-align: center; padding: 6rem 1.5rem;">
            <h1 style="color: #0B3C73; font-size: 4rem;">"404"</h1>
            <p style="margin-bottom: 1.5rem;">"Página no encontrada"</p>
            <a href="/" style="color: #20A564; font-weight: 600; text-decoration: none;">"← Volver al inicio"</a>
        </div>
    }
}
