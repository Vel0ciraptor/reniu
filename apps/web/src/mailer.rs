// RENIU Solar Platform — Envío de correo transaccional por SMTP
//
// Variables de entorno:
// - `SMTP_HOST`      (por defecto `smtp.hostinger.com`)
// - `SMTP_PORT`      (por defecto `465`)
// - `SMTP_TLS`       `ssl` (por defecto en 465) | `starttls` (587) | `none`
// - `SMTP_USERNAME`  (obligatoria; normalmente el correo completo)
// - `SMTP_PASSWORD`  (obligatoria)
// - `SMTP_FROM`      (por defecto `SMTP_USERNAME`)
// - `SMTP_FROM_NAME` (por defecto `RENIU S.R.L.`)
//
// Si no hay credenciales, `is_configured()` devuelve `false` y quien llame debe
// usar un mecanismo alternativo (la recuperación de contraseña deja el enlace
// en los logs del servidor para el administrador).

use std::time::Duration;

use anyhow::Context;
use lettre::message::{Mailbox, MultiPart};
use lettre::transport::smtp::authentication::{Credentials, Mechanism};
use lettre::transport::smtp::extension::ClientId;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use tracing::info;

const DEFAULT_HOST: &str = "smtp.hostinger.com";
const DEFAULT_PORT: u16 = 465;

fn env_non_empty(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// `true` cuando hay usuario y contraseña SMTP configurados.
pub fn is_configured() -> bool {
    env_non_empty("SMTP_USERNAME").is_some() && env_non_empty("SMTP_PASSWORD").is_some()
}

struct SmtpConfig {
    host: String,
    port: u16,
    tls: String,
    username: String,
    password: String,
    from: Mailbox,
}

fn config() -> anyhow::Result<SmtpConfig> {
    let username = env_non_empty("SMTP_USERNAME").context("SMTP_USERNAME no está configurado")?;
    let password = env_non_empty("SMTP_PASSWORD").context("SMTP_PASSWORD no está configurado")?;
    let host = env_non_empty("SMTP_HOST").unwrap_or_else(|| DEFAULT_HOST.to_string());
    let port = env_non_empty("SMTP_PORT")
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(DEFAULT_PORT);
    let tls = env_non_empty("SMTP_TLS")
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_else(|| {
            if port == 587 {
                "starttls".to_string()
            } else {
                "ssl".to_string()
            }
        });
    let from_address = env_non_empty("SMTP_FROM").unwrap_or_else(|| username.clone());
    let from_name = env_non_empty("SMTP_FROM_NAME").unwrap_or_else(|| "RENIU S.R.L.".to_string());

    let from = format!("{from_name} <{from_address}>")
        .parse::<Mailbox>()
        .context("SMTP_FROM no es un correo válido")?;

    Ok(SmtpConfig {
        host,
        port,
        tls,
        username,
        password,
        from,
    })
}

fn build_transport(config: &SmtpConfig) -> anyhow::Result<AsyncSmtpTransport<Tokio1Executor>> {
    let builder = match config.tls.as_str() {
        "none" => {
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.host).port(config.port)
        }
        "starttls" => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host)
            .context("SMTP_HOST inválido para STARTTLS")?
            .port(config.port),
        _ => AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host)
            .context("SMTP_HOST inválido para SSL/TLS")?
            .port(config.port),
    };

    Ok(builder
        .credentials(Credentials::new(
            config.username.clone(),
            config.password.clone(),
        ))
        .hello_name(ClientId::Domain(config.host.clone()))
        .authentication(vec![Mechanism::Plain, Mechanism::Login])
        .timeout(Some(Duration::from_secs(20)))
        .build())
}

fn esc(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Envía el correo con el enlace para restablecer la contraseña.
pub async fn send_password_reset(
    to_email: &str,
    display_name: &str,
    link: &str,
    minutes: i64,
) -> anyhow::Result<()> {
    let config = config()?;
    let transport = build_transport(&config)?;

    let to = to_email
        .parse::<Mailbox>()
        .context("El correo de destino no es válido")?;

    let name = esc(display_name);
    let link_html = esc(link);
    let link_text = link;

    let plain = format!(
        "Hola {display_name},\n\n\
         Recibimos una solicitud para restablecer la contraseña de tu cuenta RENIU.\n\
         Abre este enlace para crear una nueva contraseña (vence en {minutes} minutos):\n\n\
         {link_text}\n\n\
         Si no solicitaste este cambio, ignora este mensaje: tu contraseña actual sigue siendo válida.\n\n\
         RENIU S.R.L."
    );

    let html = format!(
        r#"<!doctype html>
<html lang="es">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"></head>
<body style="margin:0; padding:24px; background:#F4F6F8; font-family: system-ui, -apple-system, 'Segoe UI', sans-serif;">
  <div style="max-width:520px; margin:0 auto; background:#ffffff; border:1px solid #E8EEF4; border-radius:16px; padding:32px;">
    <p style="margin:0 0 8px; color:#0B3C73; font-weight:800; letter-spacing:0.05em;">RENIU</p>
    <h1 style="margin:0 0 16px; color:#0B3C73; font-size:22px;">Restablecer contraseña</h1>
    <p style="color:#17324D; line-height:1.6;">Hola {name},</p>
    <p style="color:#17324D; line-height:1.6;">
      Recibimos una solicitud para restablecer la contraseña de tu cuenta RENIU.
      Pulsa el botón para crear una nueva. El enlace vence en {minutes} minutos.
    </p>
    <p style="text-align:center; margin:28px 0;">
      <a href="{link_html}" style="display:inline-block; background:#20A564; color:#ffffff; text-decoration:none; font-weight:700; padding:14px 22px; border-radius:10px;">
        Crear nueva contraseña
      </a>
    </p>
    <p style="color:#5A6B7B; font-size:13px; line-height:1.6; word-break:break-all;">
      Si el botón no funciona, copia y pega este enlace:<br>{link_html}
    </p>
    <p style="color:#5A6B7B; font-size:13px; line-height:1.6;">
      Si no solicitaste este cambio, ignora este mensaje: tu contraseña actual sigue siendo válida.
    </p>
  </div>
</body>
</html>"#
    );

    let message = Message::builder()
        .from(config.from.clone())
        .to(to)
        .subject("Restablece tu contraseña — RENIU")
        .multipart(MultiPart::alternative_plain_html(plain, html))
        .context("No se pudo construir el correo")?;

    transport
        .send(message)
        .await
        .context("El servidor SMTP rechazó el envío")?;

    info!("Correo de restablecimiento enviado a {to_email}");
    Ok(())
}
