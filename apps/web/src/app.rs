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
        <header class="site-header">
            <div class="nav-container">
                <a href="/" class="logo-brand" aria-label="RENIU S.R.L. — Inicio">
                    <img src="/img/logo-reniu.png" alt="RENIU S.R.L." class="logo-img"/>
                </a>
                <nav class="nav-links">
                    <a href="/#servicios">"Servicios"</a>
                    <a href="/#proyectos">"Proyectos"</a>
                    <a href="/#marcas">"Marcas"</a>
                    <a href="/cotizador">"Cotizador"</a>
                    <a href="/equipo">"Equipo"</a>
                    <a href="/#contacto" class="btn-nav">"Cotizar Proyecto"</a>
                    <a href="/app/login" class="nav-access">"Acceso"</a>
                </nav>
            </div>
        </header>
    }
}

#[component]
fn Footer() -> impl IntoView {
    view! {
        <footer class="footer">
            <div class="container">
                <p>
                    <strong>"RENIU S.R.L."</strong>
                    " — Ingeniería en Automatización, Energía Solar y Bombeo Hidráulico."
                </p>
                <p style="font-size: 0.85rem; margin-top: 8px; opacity: 0.85;">
                    "Calle Manuel Ignacio Salvatierra #135 | Cobertura a Nivel Nacional"
                </p>
            </div>
        </footer>
    }
}

#[component]
fn WhatsAppFloat() -> impl IntoView {
    view! {
        <a
            class="wa-float"
            href="https://wa.me/59157519664?text=Hola%20Reniu%20S.R.L.,%20quisiera%20solicitar%20informaci%C3%B3n%20sobre%20sus%20servicios."
            target="_blank"
            rel="noopener noreferrer"
        >
            "WhatsApp Directo"
        </a>
    }
}

// ─── Páginas públicas ─────────────────────────────────────────────────────────

#[component]
fn HomePage() -> impl IntoView {
    view! {
        <div class="home-v2">
            <HeroSection/>
            <ServicesSection/>
            <ProjectsSection/>
            <BrandsSection/>
            <ContactSection/>
            <script src="/js/home.js"></script>
        </div>
    }
}

#[component]
fn HeroSection() -> impl IntoView {
    view! {
        <section class="hero">
            <div class="hero-container">
                <div>
                    <span class="badge">"Cobertura a Nivel Nacional - Bolivia"</span>
                    <h1>
                        "Ingeniería en "
                        <span>"Energía Solar"</span>
                        ", Bombeo y Automatización"
                    </h1>
                    <p>
                        "Desarrollamos proyectos llave en mano con cálculo de energía a medida, "
                        "equipos certificados y soporte técnico especializado para media y alta potencia."
                    </p>
                    <div class="hero-buttons">
                        <a href="#contacto" class="btn-cta">"Solicitar Cálculo a Medida"</a>
                        <a href="#proyectos" class="btn-ghost">"Ver Casos de Éxito"</a>
                    </div>
                </div>

                <div class="hero-card">
                    <h3>"¿Por qué elegir Reniu S.R.L.?"</h3>
                    <ul class="hero-list">
                        <li>
                            <span class="check-mark">"✓"</span>
                            <div>
                                <strong>"Ingeniería a Medida: "</strong>
                                "Dimensionamiento exacto de potencia y caudal según tu requerimiento real."
                            </div>
                        </li>
                        <li>
                            <span class="check-mark">"✓"</span>
                            <div>
                                <strong>"Media y Alta Potencia: "</strong>
                                "Capacidad técnica para industrias, agroindustria y grandes infraestructuras."
                            </div>
                        </li>
                        <li>
                            <span class="check-mark">"✓"</span>
                            <div>
                                <strong>"Electromovilidad: "</strong>
                                "Experiencia en electrolineras de carga de alta velocidad."
                            </div>
                        </li>
                        <li>
                            <span class="check-mark">"✓"</span>
                            <div>
                                <strong>"Respaldo Total: "</strong>
                                "Equipamiento certificado y servicio técnico postventa garantizado."
                            </div>
                        </li>
                    </ul>
                </div>
            </div>
        </section>
    }
}

#[component]
fn ServicesSection() -> impl IntoView {
    view! {
        <section id="servicios" class="services-bg">
            <div class="container">
                <div class="section-header">
                    <h2>"Soluciones Integrales de Ingeniería"</h2>
                    <p>
                        "Combinamos eficiencia energética, control industrial y tecnología hidráulica "
                        "para optimizar tus costos operativos."
                    </p>
                </div>

                <div class="services-grid">
                    <ServiceCard
                        badge="ENERGÍA FOTOVOLTAICA"
                        title="Paneles Solares y Electromovilidad"
                        desc="Proyectos llave en mano diseñados para maximizar el ahorro energético y garantizar autonomía eléctrica."
                        items=vec![
                            "Sistemas Aislados (Off-Grid) con bancos de baterías",
                            "Sistemas Conectados a Red (On-Grid)",
                            "Sistemas Híbridos de respaldo continuo",
                            "Infraestructura para Electrolineras de alta velocidad",
                        ]
                        audience="Sectores: Hogares, Agro, Comercios y Grandes Industrias"
                    />
                    <ServiceCard
                        badge="SISTEMAS HIDRÁULICOS"
                        title="Bombeo Solar y Convencional"
                        desc="Sistemas hidráulicos de alto rendimiento para extracción, trasvase y presurización de agua en cualquier terreno."
                        items=vec![
                            "Bombas Sumergibles y para Pozos Profundos",
                            "Bombas de Superficie y Centrífugas",
                            "Sistemas de bombeo para Piscinas",
                            "Alimentación 100% solar o híbrida",
                        ]
                        audience="Sectores: Agroindustria, Ganadería y Grandes Industrias"
                    />
                    <ServiceCard
                        badge="CONTROL Y TELEMETRÍA"
                        title="Automatización Industrial y Oficina"
                        desc="Modernizamos líneas de producción, sistemas de riego y edificios mediante control inteligente y monitoreo remoto."
                        items=vec![
                            "Automatización de Procesos Industriales",
                            "Diseño y armado de Tableros Eléctricos",
                            "Sistemas de Riego Agrícola automatizado",
                            "Telemetría, monitoreo remoto y Domótica",
                        ]
                        audience="Sectores: Plantas Industriales, Agro y Oficinas"
                    />
                </div>

                <div class="extra-services">
                    <div class="extra-item">
                        <h4>"Mantenimiento y Reparación"</h4>
                        <span>"Servicio preventivo y correctivo de equipos"</span>
                    </div>
                    <div class="extra-item">
                        <h4>"Perforación de Pozos"</h4>
                        <span>"Estudio y ejecución hidráulica completa"</span>
                    </div>
                    <div class="extra-item">
                        <h4>"Asesoría Técnica"</h4>
                        <span>"Auditoría y cálculo de media/alta potencia"</span>
                    </div>
                    <div class="extra-item">
                        <h4>"Electromovilidad"</h4>
                        <span>"Cargadores vehiculares de alta velocidad"</span>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[component]
fn ServiceCard(
    badge: &'static str,
    title: &'static str,
    desc: &'static str,
    items: Vec<&'static str>,
    audience: &'static str,
) -> impl IntoView {
    view! {
        <div class="service-card">
            <div>
                <span class="service-badge">{badge}</span>
                <h3>{title}</h3>
                <p>{desc}</p>
                <ul class="service-tags">
                    {items
                        .into_iter()
                        .map(|item| view! { <li>{item}</li> })
                        .collect_view()}
                </ul>
            </div>
            <div class="target-audience">{audience}</div>
        </div>
    }
}

#[component]
fn ProjectsSection() -> impl IntoView {
    view! {
        <section id="proyectos">
            <div class="container">
                <div class="section-header">
                    <h2>"Proyectos y Experiencia Comprobada"</h2>
                    <p>"Resultados reales ejecutados junto a empresas líderes del sector productivo y energético."</p>
                </div>

                <div class="projects-grid">
                    <div class="project-card">
                        <div class="project-banner">"Automatización Industrial"</div>
                        <div class="project-content">
                            <h3>"Plantas de Alimento Balanceado (Ovoprot, Prosayal y otros)"</h3>
                            <p>"Ingeniería, tableros de control y automatización integral de procesos industriales para optimización de dosificación y producción continua."</p>
                        </div>
                    </div>
                    <div class="project-card">
                        <div class="project-banner">"Electromovilidad"</div>
                        <div class="project-content">
                            <h3>"Primera Electrolinera de Santa Cruz (Electropoint)"</h3>
                            <p>"Participación técnica colaborativa en la implementación de infraestructura de carga rápida para vehículos eléctricos en Santa Cruz."</p>
                        </div>
                    </div>
                    <div class="project-card">
                        <div class="project-banner">"Agro y Bombeo"</div>
                        <div class="project-content">
                            <h3>"Cabañas El Shofar"</h3>
                            <p>"Automatización completa del corral principal e implementación de sistemas de bombeo de agua para riego y alimentación ganadera."</p>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[component]
fn BrandsSection() -> impl IntoView {
    view! {
        <section id="marcas" class="brands-section">
            <div class="container">
                <p>"Trabajamos exclusivamente con marcas líderes certificadas"</p>
                <div class="brands-grid">
                    <div class="brand-pill">"GRUNDFOS"</div>
                    <div class="brand-pill">"LORENTZ"</div>
                    <div class="brand-pill">"SCHNEIDER ELECTRIC"</div>
                    <div class="brand-pill">"SIEMENS"</div>
                    <div class="brand-pill">"HUAWEI"</div>
                </div>
            </div>
        </section>
    }
}

#[component]
fn ContactSection() -> impl IntoView {
    view! {
        <section id="contacto">
            <div class="container">
                <div class="contact-grid">
                    <div class="contact-info">
                        <h3>"Hablemos de tu próximo proyecto"</h3>
                        <p>
                            "Nuestro equipo de ingeniería evalúa tu requerimiento y te entrega una "
                            "propuesta técnica dimensionada a tu medida en cualquier punto de Bolivia."
                        </p>

                        <div class="info-item">
                            <h4>"WhatsApp Empresarial"</h4>
                            <p>"+591 57519664"</p>
                        </div>
                        <div class="info-item">
                            <h4>"Correo Electrónico"</h4>
                            <p>"atención@reniusrl.com"</p>
                        </div>
                        <div class="info-item">
                            <h4>"Oficina Central"</h4>
                            <p>
                                "Calle Manuel Ignacio Salvatierra #135, Santa Cruz, Bolivia"
                                <br/>
                                <small>"Atención y ejecución de proyectos a nivel nacional"</small>
                            </p>
                        </div>
                    </div>

                    <div class="contact-form">
                        <h3>"Solicitar Cotización Rápida"</h3>
                        <form id="whatsappForm">
                            <div class="form-group">
                                <label for="nombre">"Nombre o Empresa *"</label>
                                <input type="text" id="nombre" required placeholder="Ej. Agropecuaria del Norte"/>
                            </div>
                            <div class="form-group">
                                <label for="sector">"Sector *"</label>
                                <select id="sector" required>
                                    <option value="Industria">"Industria / Fábrica"</option>
                                    <option value="Agro / Ganadería">"Agro / Ganadería"</option>
                                    <option value="Comercio / Oficina">"Comercio / Oficina"</option>
                                    <option value="Hogar / Residencial">"Hogar / Residencial"</option>
                                </select>
                            </div>
                            <div class="form-group">
                                <label for="servicio">"Solución requerida *"</label>
                                <select id="servicio" required>
                                    <option value="Paneles Solares">"Paneles Solares (On-Grid / Off-Grid / Híbrido)"</option>
                                    <option value="Bombas de Agua Solares">"Bombas de Agua Solares"</option>
                                    <option value="Bombas de Agua Convencionales">"Bombas de Agua Convencionales"</option>
                                    <option value="Automatización Industrial / Tableros">"Automatización Industrial / Tableros Eléctricos"</option>
                                    <option value="Riego Automatizado / Telemetría">"Riego Automatizado / Telemetría"</option>
                                    <option value="Electrolinera / Media-Alta Potencia">"Electrolinera / Media y Alta Potencia"</option>
                                    <option value="Perforación de Pozo / Mantenimiento">"Perforación de Pozo / Mantenimiento"</option>
                                </select>
                            </div>
                            <div class="form-group">
                                <label for="ciudad">"Ciudad / Departamento *"</label>
                                <input type="text" id="ciudad" required placeholder="Ej. Santa Cruz, Cochabamba, Beni..."/>
                            </div>
                            <div class="form-group">
                                <label for="detalle">"Detalles técnicos (opcional)"</label>
                                <textarea id="detalle" rows="3" placeholder="Ej. Necesito bombear agua de un pozo de 80m o cotizar sistema solar de 50kW..."></textarea>
                            </div>
                            <button type="submit" class="btn-submit">"Enviar Consulta por WhatsApp"</button>
                        </form>
                    </div>
                </div>
            </div>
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
                <p><strong>"WhatsApp: "</strong>"+591 57519664"</p>
                <p><strong>"Correo: "</strong>"atención@reniusrl.com"</p>
                <p><strong>"Dirección: "</strong>"Calle Manuel Ignacio Salvatierra #135, Santa Cruz"</p>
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
