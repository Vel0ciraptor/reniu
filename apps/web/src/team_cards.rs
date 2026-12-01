// RENIU Solar Platform — Tarjetas digitales del equipo (/personal)
//
// Fuente de datos: tabla `employees` (la misma que alimenta
// `/api/public/team`). Si la base de datos no responde o el perfil todavía no
// existe, se usa un respaldo local para que las etiquetas NFC sigan abriendo
// una tarjeta válida.
//
// Cada tarjeta es autónoma: HTML, CSS, logo, QR y vCard viajan embebidos en la
// respuesta. No depende de JavaScript de terceros ni de archivos estáticos.

use axum::{
    extract::Path,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect, Response},
    Extension,
};
use reniu_database::DbPool;
use reniu_employees::{qr::generate_qr_svg, EmployeePublicProfile};

const CARD_TEMPLATE: &str = include_str!("team_card_template.html");
const INDEX_TEMPLATE: &str = include_str!("team_index_template.html");

const SITE: &str = "https://www.reniusrl.com";
const DEFAULT_LOCATION: &str = "Monseñor Salvatierra 135, Santa Cruz";

// ─── Iconos (SVG inline) ─────────────────────────────────────────────────────
const ICON_PHONE: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6A19.79 19.79 0 0 1 2.12 4.18 2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72c.13.96.36 1.9.7 2.81a2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45c.91.34 1.85.57 2.81.7A2 2 0 0 1 22 16.92z"/></svg>"#;
const ICON_WHATSAPP: &str = r#"<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M17.472 14.382c-.297-.149-1.758-.867-2.03-.967-.273-.099-.471-.148-.67.15-.197.297-.767.966-.94 1.164-.173.199-.347.223-.644.075-.297-.15-1.255-.463-2.39-1.475-.883-.788-1.48-1.761-1.653-2.059-.173-.297-.018-.458.13-.606.134-.133.298-.347.446-.52.149-.174.198-.298.298-.497.099-.198.05-.371-.025-.52-.075-.149-.669-1.612-.916-2.207-.242-.579-.487-.5-.669-.51-.173-.008-.371-.01-.57-.01-.198 0-.52.074-.792.372-.272.297-1.04 1.016-1.04 2.479 0 1.462 1.065 2.875 1.213 3.074.149.198 2.096 3.2 5.077 4.487.709.306 1.262.489 1.694.625.712.227 1.36.195 1.871.118.571-.085 1.758-.719 2.006-1.413.248-.694.248-1.289.173-1.413-.074-.124-.272-.198-.57-.347m-5.421 7.403h-.004a9.87 9.87 0 0 1-5.031-1.378l-.361-.214-3.741.982.998-3.648-.235-.374a9.86 9.86 0 0 1-1.51-5.26c.001-5.45 4.436-9.884 9.888-9.884 2.64 0 5.122 1.03 6.988 2.898a9.825 9.825 0 0 1 2.893 6.994c-.003 5.45-4.437 9.884-9.885 9.884m8.413-18.297A11.815 11.815 0 0 0 12.05 0C5.495 0 .16 5.335.157 11.892c0 2.096.547 4.142 1.588 5.945L.057 24l6.305-1.654a11.882 11.882 0 0 0 5.683 1.448h.005c6.554 0 11.89-5.335 11.893-11.893a11.821 11.821 0 0 0-3.48-8.413z"/></svg>"#;
const ICON_MAIL: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2.5" y="4.5" width="19" height="15" rx="2.5"/><path d="m3 7 8.3 5.6a1.3 1.3 0 0 0 1.4 0L21 7"/></svg>"#;
const ICON_PIN: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20.5 10.2c0 6.2-8.5 11.6-8.5 11.6S3.5 16.4 3.5 10.2a8.5 8.5 0 0 1 17 0Z"/><circle cx="12" cy="10" r="2.8"/></svg>"#;
const ICON_GLOBE: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9.2"/><path d="M2.8 12h18.4M12 2.8c2.4 2.5 3.7 5.8 3.7 9.2s-1.3 6.7-3.7 9.2c-2.4-2.5-3.7-5.8-3.7-9.2S9.6 5.3 12 2.8Z"/></svg>"#;
const ICON_COPY: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="9" y="9" width="12" height="12" rx="2.5"/><path d="M5.5 15H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v.5"/></svg>"#;
const ICON_ARROW: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M7 17 17 7M8 7h9v9"/></svg>"#;

// ─── Respaldo local (si la BD no está disponible) ────────────────────────────
struct Fallback {
    slug: &'static str,
    full_name: &'static str,
    job_title: &'static str,
    bio: &'static str,
    phone: &'static str,
    whatsapp: &'static str,
    email: &'static str,
    location: &'static str,
}

const FALLBACK: &[Fallback] = &[
    Fallback {
        slug: "oscar-zabala",
        full_name: "Oscar Zabala",
        job_title: "Gerente General",
        bio: "Estrategia, ingeniería y proyectos llave en mano.",
        phone: "+59176382164",
        whatsapp: "+59176382164",
        email: "ozabala@reniusrl.com",
        location: DEFAULT_LOCATION,
    },
    Fallback {
        slug: "marcos-lopes",
        full_name: "Marcos Lopes",
        job_title: "Ing. de Producción",
        bio: "Producción, montaje y control de calidad en obra.",
        phone: "+59171800988",
        whatsapp: "+59171800988",
        email: "mlopes@reniusrl.com",
        location: DEFAULT_LOCATION,
    },
    Fallback {
        slug: "mario-sandi",
        full_name: "Mario Sandi",
        job_title: "Gerente Automatización",
        bio: "Automatización industrial, tableros y telemetría.",
        phone: "+59175555565",
        whatsapp: "+59175555565",
        email: "msandi@reniusrl.com",
        location: DEFAULT_LOCATION,
    },
    Fallback {
        slug: "rodrigo-rueda",
        full_name: "Rodrigo Rueda",
        job_title: "Gerente Solar",
        bio: "Sistemas fotovoltaicos, bombeo solar y electromovilidad.",
        phone: "+59173187833",
        whatsapp: "+59173187833",
        email: "rrueda@reniusrl.com",
        location: DEFAULT_LOCATION,
    },
];

#[derive(Clone)]
struct CardData {
    full_name: String,
    job_title: String,
    bio: Option<String>,
    phone: Option<String>,
    whatsapp: Option<String>,
    email: Option<String>,
    location: Option<String>,
    website: Option<String>,
    photo_url: Option<String>,
}

impl CardData {
    fn from_profile(profile: EmployeePublicProfile) -> Self {
        Self {
            full_name: profile.full_name,
            job_title: profile.job_title,
            bio: profile.bio,
            phone: profile.phone,
            whatsapp: profile.whatsapp,
            email: profile.email,
            location: profile.location,
            website: profile.website_url,
            photo_url: profile.photo_url,
        }
    }

    fn from_fallback(member: &Fallback) -> Self {
        Self {
            full_name: member.full_name.to_string(),
            job_title: member.job_title.to_string(),
            bio: Some(member.bio.to_string()),
            phone: Some(member.phone.to_string()),
            whatsapp: Some(member.whatsapp.to_string()),
            email: Some(member.email.to_string()),
            location: Some(member.location.to_string()),
            website: Some(SITE.to_string()),
            photo_url: None,
        }
    }
}

// ─── Handlers ────────────────────────────────────────────────────────────────

pub async fn index(Extension(pool): Extension<Option<DbPool>>) -> Response {
    let members = load_all(pool.as_ref()).await;
    html_response(render_index(&members))
}

pub async fn card_page(
    Extension(pool): Extension<Option<DbPool>>,
    Path(name): Path<String>,
) -> Response {
    match load(pool.as_ref(), &name).await {
        Some(card) => html_response(render_card(&card)),
        None => Redirect::temporary("/personal").into_response(),
    }
}

pub async fn card_vcf(
    Extension(pool): Extension<Option<DbPool>>,
    Path(name): Path<String>,
) -> Response {
    let Some(card) = load(pool.as_ref(), &name).await else {
        return (StatusCode::NOT_FOUND, "Tarjeta no encontrada").into_response();
    };

    let url = canonical_url(&card);
    let vcf = build_vcf(&card, &url);
    let filename = format!("{}.vcf", card.full_name.trim());
    let disposition = format!("attachment; filename=\"{filename}\"");

    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/vcard; charset=utf-8"),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        disposition
            .parse()
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
    );
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=300"),
    );

    (StatusCode::OK, headers, vcf).into_response()
}

// ─── Carga de datos ──────────────────────────────────────────────────────────

async fn load(pool: Option<&DbPool>, name: &str) -> Option<CardData> {
    if let Some(pool) = pool {
        let key = normalize(name);

        if let Ok(profile) = reniu_employees::get_employee_public_profile(pool, &key).await {
            return Some(CardData::from_profile(profile));
        }

        // Algunos perfiles podrían haberse guardado con espacios en el slug.
        let raw = name.trim();
        if raw != key {
            if let Ok(profile) = reniu_employees::get_employee_public_profile(pool, raw).await {
                return Some(CardData::from_profile(profile));
            }
        }
    }

    fallback(name).map(CardData::from_fallback)
}

async fn load_all(pool: Option<&DbPool>) -> Vec<CardData> {
    if let Some(pool) = pool {
        if let Ok(list) = reniu_employees::list_published_employees(pool).await {
            if !list.is_empty() {
                return list.into_iter().map(CardData::from_profile).collect();
            }
        }
    }

    FALLBACK.iter().map(CardData::from_fallback).collect()
}

fn fallback(name: &str) -> Option<&'static Fallback> {
    let key = normalize(name);
    FALLBACK.iter().find(|member| member.slug == key)
}

// ─── Render ──────────────────────────────────────────────────────────────────

fn render_card(card: &CardData) -> String {
    let full_name = card.full_name.trim();
    let (first, _last) = split_name(full_name);
    let initials = initials(full_name);
    let job_title = card.job_title.trim();

    let phone = clean(card.phone.as_deref());
    let whatsapp = clean(card.whatsapp.as_deref());
    let email = clean(card.email.as_deref());
    let location = clean(card.location.as_deref()).unwrap_or(DEFAULT_LOCATION);
    let website = clean(card.website.as_deref()).unwrap_or(SITE);

    let phone_display = phone.map(format_phone);
    let wa_digits = whatsapp.map(digits_only);
    let maps = maps_url(location);
    let website_display = display_website(website);

    let url = canonical_url(card);
    let vcf = build_vcf(card, &url);
    let vcf_uri = format!(
        "data:text/vcard;charset=utf-8,{}",
        percent_encode(vcf.as_bytes())
    );
    let vcf_name = format!("{full_name}.vcf");

    let avatar = match resolve_photo(card.photo_url.as_deref()) {
        Some(photo) => format!("<img src=\"{}\" alt=\"{}\">", esc(&photo), esc(full_name)),
        None => esc(&initials),
    };

    let tagline = card
        .bio
        .as_deref()
        .map(str::trim)
        .filter(|bio| !bio.is_empty())
        .map(|bio| format!("<p class=\"tagline\">{}</p>", esc(bio)))
        .unwrap_or_default();

    let quick_actions = render_quick_actions(
        &first,
        phone.as_deref(),
        wa_digits.as_deref(),
        email.as_deref(),
        &maps,
    );

    let info_rows = render_info_rows(
        phone.as_deref(),
        phone_display.as_deref(),
        email.as_deref(),
        website,
        &website_display,
        location,
        &maps,
    );

    let title_tag = format!("{full_name} — {job_title} | RENIU");
    let og_title = format!("{full_name} — {job_title}");
    let meta_desc = format!(
        "Tarjeta digital de {full_name}, {job_title} de Reniu S.R.L. Guarda el contacto, llama, escribe por WhatsApp o visita la oficina."
    );
    let qr = qr_svg(&url);

    CARD_TEMPLATE
        .replace("{{TITLE_TAG}}", &esc(&title_tag))
        .replace("{{META_DESC}}", &esc(&meta_desc))
        .replace("{{CANONICAL}}", &url)
        .replace("{{OG_TITLE}}", &esc(&og_title))
        .replace("{{AVATAR}}", &avatar)
        .replace("{{NAME}}", &esc(full_name))
        .replace("{{ROLE}}", &esc(job_title))
        .replace("{{TAGLINE}}", &tagline)
        .replace("{{VCF_URI}}", &vcf_uri)
        .replace("{{VCF_NAME}}", &esc(&vcf_name))
        .replace("{{QUICK_ACTIONS}}", &quick_actions)
        .replace("{{INFO_ROWS}}", &info_rows)
        .replace("{{QR_SVG}}", &qr)
        .replace("{{VCARD_JSON}}", &js_string(&vcf))
        .replace("{{SHARE_URL_JS}}", &js_string(&url))
        .replace("{{FULL_NAME_JS}}", &js_string(full_name))
        .replace("{{JOB_TITLE_JS}}", &js_string(job_title))
        .replace("{{FILE_NAME_JS}}", &js_string(&vcf_name))
}

fn render_quick_actions(
    first: &str,
    phone: Option<&str>,
    whatsapp: Option<&str>,
    email: Option<&str>,
    maps: &str,
) -> String {
    let mut out = String::new();

    if let Some(phone) = phone {
        out.push_str(&format!(
            "<a href=\"tel:{}\" aria-label=\"Llamar a {}\"><span class=\"ico\">{ICON_PHONE}</span>Llamar</a>",
            esc(&phone_href(phone)),
            esc(first)
        ));
    }

    if let Some(digits) = whatsapp {
        let message = format!("Hola {first}, te contacto desde tu tarjeta digital RENIU.");
        out.push_str(&format!(
            "<a class=\"wa\" href=\"https://wa.me/{}?text={}\" target=\"_blank\" rel=\"noopener noreferrer\" aria-label=\"Escribir por WhatsApp a {}\"><span class=\"ico\">{ICON_WHATSAPP}</span>WhatsApp</a>",
            esc(digits),
            percent_encode(message.as_bytes()),
            esc(first)
        ));
    }

    if let Some(email) = email {
        let subject = percent_encode("Contacto desde tu tarjeta digital RENIU".as_bytes());
        out.push_str(&format!(
            "<a href=\"mailto:{}?subject={}\" aria-label=\"Enviar correo a {}\"><span class=\"ico\">{ICON_MAIL}</span>Correo</a>",
            esc(email),
            subject,
            esc(first)
        ));
    }

    out.push_str(&format!(
        "<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\" aria-label=\"Ver ubicación en el mapa\"><span class=\"ico\">{ICON_PIN}</span>Ubicación</a>",
        esc(maps)
    ));

    out
}

fn render_info_rows(
    phone: Option<&str>,
    phone_display: Option<&str>,
    email: Option<&str>,
    website: &str,
    website_display: &str,
    location: &str,
    maps: &str,
) -> String {
    let mut out = String::new();

    if let (Some(phone), Some(display)) = (phone, phone_display) {
        out.push_str(&format!(
            "<li><a class=\"row-main\" href=\"tel:{}\"><span class=\"i-ico\">{ICON_PHONE}</span><span class=\"txt\"><span class=\"k\">Teléfono</span><span class=\"v\">{}</span></span></a><button class=\"copy\" type=\"button\" data-copy=\"{}\" aria-label=\"Copiar teléfono\">{ICON_COPY}</button></li>",
            esc(&phone_href(phone)),
            esc(display),
            esc(display)
        ));
    }

    if let Some(email) = email {
        out.push_str(&format!(
            "<li><a class=\"row-main\" href=\"mailto:{}\"><span class=\"i-ico\">{ICON_MAIL}</span><span class=\"txt\"><span class=\"k\">Correo</span><span class=\"v\">{}</span></span></a><button class=\"copy\" type=\"button\" data-copy=\"{}\" aria-label=\"Copiar correo\">{ICON_COPY}</button></li>",
            esc(email),
            esc(email),
            esc(email)
        ));
    }

    out.push_str(&format!(
        "<li><a class=\"row-main\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\"><span class=\"i-ico\">{ICON_GLOBE}</span><span class=\"txt\"><span class=\"k\">Sitio web</span><span class=\"v\">{}</span></span></a><button class=\"copy\" type=\"button\" data-copy=\"{}\" aria-label=\"Copiar sitio web\">{ICON_COPY}</button></li>",
        esc(website),
        esc(website_display),
        esc(website)
    ));

    out.push_str(&format!(
        "<li><a class=\"row-main\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\"><span class=\"i-ico\">{ICON_PIN}</span><span class=\"txt\"><span class=\"k\">Oficina</span><span class=\"v v-wrap\">{}</span></span></a><span class=\"copy\" aria-hidden=\"true\">{ICON_ARROW}</span></li>",
        esc(maps),
        esc(location)
    ));

    out
}

fn render_index(members: &[CardData]) -> String {
    let mut list = String::new();

    for member in members {
        let name = member.full_name.trim();
        list.push_str(&format!(
            "<a class=\"member\" href=\"/personal/{}\"><span class=\"member-avatar\">{}</span><span class=\"member-txt\"><strong>{}</strong><span>{}</span></span><span class=\"member-arrow\">{ICON_ARROW}</span></a>",
            encode_path(name),
            esc(&initials(name)),
            esc(name),
            esc(member.job_title.trim())
        ));
    }

    INDEX_TEMPLATE.replace("{{MEMBERS}}", &list)
}

// ─── vCard ───────────────────────────────────────────────────────────────────

fn canonical_url(card: &CardData) -> String {
    format!("{SITE}/personal/{}", encode_path(card.full_name.trim()))
}

fn build_vcf(card: &CardData, url: &str) -> String {
    let full_name = card.full_name.trim();
    let (first, last) = split_name(full_name);
    let location = clean(card.location.as_deref()).unwrap_or(DEFAULT_LOCATION);
    let (street, city) = split_location(location);

    let mut vcf = String::with_capacity(512);
    vcf.push_str("BEGIN:VCARD\r\n");
    vcf.push_str("VERSION:3.0\r\n");
    vcf.push_str(&format!(
        "N:{};{};;;\r\n",
        vcard_text(&last),
        vcard_text(&first)
    ));
    vcf.push_str(&format!("FN:{}\r\n", vcard_text(full_name)));
    vcf.push_str("ORG:Reniu S.R.L.\r\n");
    vcf.push_str(&format!("TITLE:{}\r\n", vcard_text(card.job_title.trim())));

    if let Some(phone) = clean(card.phone.as_deref()) {
        vcf.push_str(&format!("TEL;TYPE=CELL:{phone}\r\n"));
    }
    if let Some(email) = clean(card.email.as_deref()) {
        vcf.push_str(&format!("EMAIL:{email}\r\n"));
    }

    vcf.push_str(&format!("URL:{url}\r\n"));
    vcf.push_str(&format!(
        "ADR:;;{};{};;;\r\n",
        vcard_text(&street),
        vcard_text(&city)
    ));
    vcf.push_str("END:VCARD\r\n");
    vcf
}

// ─── Utilidades ──────────────────────────────────────────────────────────────

fn clean(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

fn normalize(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut last_dash = false;

    for ch in name.trim().to_lowercase().chars() {
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' | 'ã' => Some('a'),
            'é' | 'è' | 'ë' | 'ê' => Some('e'),
            'í' | 'ì' | 'ï' | 'î' => Some('i'),
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => Some('o'),
            'ú' | 'ù' | 'ü' | 'û' => Some('u'),
            'ñ' => Some('n'),
            'ç' => Some('c'),
            ' ' | '_' | '.' => Some('-'),
            c if c.is_ascii_alphanumeric() || c == '-' => Some(c),
            _ => None,
        };

        if let Some(c) = mapped {
            if c == '-' {
                if last_dash || out.is_empty() {
                    continue;
                }
                last_dash = true;
            } else {
                last_dash = false;
            }
            out.push(c);
        }
    }

    out.trim_matches('-').to_string()
}

fn split_name(full_name: &str) -> (String, String) {
    let mut parts = full_name.trim().splitn(2, char::is_whitespace);
    let first = parts.next().unwrap_or("").to_string();
    let last = parts.next().unwrap_or("").trim().to_string();
    (first, last)
}

fn split_location(location: &str) -> (String, String) {
    match location.rsplit_once(',') {
        Some((street, city)) => (street.trim().to_string(), city.trim().to_string()),
        None => (location.trim().to_string(), String::new()),
    }
}

fn initials(full_name: &str) -> String {
    let mut out = String::new();

    for word in full_name.split_whitespace() {
        if let Some(ch) = word.chars().next() {
            out.extend(ch.to_uppercase());
            if out.chars().count() >= 2 {
                break;
            }
        }
    }

    if out.is_empty() {
        "R".to_string()
    } else {
        out
    }
}

fn format_phone(raw: &str) -> String {
    let digits = digits_only(raw);

    if raw.trim_start().starts_with("+591") && digits.len() == 11 && digits.starts_with("591") {
        return format!("+591 {}", &digits[3..]);
    }

    raw.trim().to_string()
}

fn digits_only(raw: &str) -> String {
    raw.chars().filter(char::is_ascii_digit).collect()
}

fn phone_href(raw: &str) -> String {
    let mut out = String::new();

    for ch in raw.chars() {
        if ch.is_ascii_digit() {
            out.push(ch);
        } else if ch == '+' && out.is_empty() {
            out.push('+');
        }
    }

    out
}

fn maps_url(location: &str) -> String {
    format!(
        "https://www.google.com/maps/search/?api=1&query={}",
        percent_encode(location.as_bytes())
    )
}

fn display_website(url: &str) -> String {
    let mut value = url.trim();
    value = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))
        .unwrap_or(value);
    value = value.strip_prefix("www.").unwrap_or(value);
    value.trim_end_matches('/').to_string()
}

fn resolve_photo(raw: Option<&str>) -> Option<String> {
    let raw = clean(raw)?;

    if raw.starts_with("https://") || raw.starts_with("http://") {
        Some(raw.to_string())
    } else if raw.starts_with('/') {
        Some(format!("{SITE}{raw}"))
    } else {
        None
    }
}

fn qr_svg(url: &str) -> String {
    match generate_qr_svg(url) {
        Ok(svg) => {
            let start = svg.find("<svg").unwrap_or(0);
            svg[start..].replace("#000", "#053373")
        }
        Err(error) => {
            tracing::error!("No se pudo generar el QR de {url}: {error}");
            String::new()
        }
    }
}

fn percent_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);

    for &byte in bytes {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }

    out
}

fn encode_path(value: &str) -> String {
    percent_encode(value.as_bytes())
}

fn esc(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn vcard_text(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
}

fn js_string(value: &str) -> String {
    let encoded = serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string());

    encoded
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

fn html_response(body: String) -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=300"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        body,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> CardData {
        CardData::from_fallback(&FALLBACK[0])
    }

    #[test]
    fn normalizes_names_to_slugs() {
        assert_eq!(normalize("Oscar Zabala"), "oscar-zabala");
        assert_eq!(normalize("  OSCAR   ZABALA "), "oscar-zabala");
        assert_eq!(normalize("oscar-zabala"), "oscar-zabala");
        assert_eq!(normalize("Monseñor"), "monsenor");
    }

    #[test]
    fn builds_a_vcard_with_the_card_url() {
        let card = sample();
        let url = canonical_url(&card);
        let vcf = build_vcf(&card, &url);

        assert_eq!(url, "https://www.reniusrl.com/personal/Oscar%20Zabala");
        assert!(vcf.starts_with("BEGIN:VCARD\r\nVERSION:3.0\r\n"));
        assert!(vcf.contains("FN:Oscar Zabala\r\n"));
        assert!(vcf.contains("TITLE:Gerente General\r\n"));
        assert!(vcf.contains("TEL;TYPE=CELL:+59176382164\r\n"));
        assert!(vcf.contains("URL:https://www.reniusrl.com/personal/Oscar%20Zabala\r\n"));
        assert!(vcf.contains("ADR:;;Monseñor Salvatierra 135;Santa Cruz;;;\r\n"));
        assert!(vcf.ends_with("END:VCARD\r\n"));
    }

    #[test]
    fn renders_a_complete_self_contained_card() {
        let html = render_card(&sample());

        assert!(html.contains("<h1>Oscar Zabala</h1>"));
        assert!(html.contains("Guardar contacto"));
        assert!(html.contains("data:text/vcard;charset=utf-8,BEGIN%3AVCARD"));
        assert!(html.contains("https://wa.me/59176382164"));
        assert!(html.contains("tel:+59176382164"));
        assert!(html.contains("mailto:ozabala@reniusrl.com"));
        assert!(html.contains("<svg"));
        assert!(!html.contains("{{"));
        assert!(!html.contains("Oscar_Zabala"));
    }

    #[test]
    fn respects_a_profile_without_optional_fields() {
        let card = CardData {
            full_name: "Ana Pérez".into(),
            job_title: "Ingeniera".into(),
            bio: None,
            phone: None,
            whatsapp: None,
            email: None,
            location: None,
            website: None,
            photo_url: None,
        };

        let html = render_card(&card);

        assert!(html.contains("<h1>Ana Pérez</h1>"));
        assert!(!html.contains("tel:"));
        assert!(!html.contains("https://wa.me/"));
        assert!(!html.contains("mailto:"));
        assert!(html.contains("Monseñor Salvatierra 135"));
        assert!(!html.contains("{{"));
    }
}
