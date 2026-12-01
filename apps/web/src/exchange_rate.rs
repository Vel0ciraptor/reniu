// RENIU — Tipo de cambio oficial del dólar estadounidense (BCB)
//
// Desde 2026 el boliviano opera con un tipo de cambio flexible: el Banco
// Central de Bolivia publica a diario el Tipo de Cambio Oficial (TCO) del
// dólar en la Tabla de Cotizaciones. Este módulo lo consulta en la página
// oficial, lo mantiene en memoria y lo refresca periódicamente.
//
// Fuente:
// https://www.bcb.gob.bo/librerias/indicadores/dolar/periodos.php
//
// Si el BCB no responde se conserva el último valor consultado. Si nunca hubo
// una consulta exitosa se usa el referencial histórico de 6,96 Bs/USD.

use std::sync::RwLock;
use std::time::Duration;

const BCB_PERIODOS: &str = "https://www.bcb.gob.bo/librerias/indicadores/dolar/periodos.php";
/// Último valor conocido antes del régimen de tipo de cambio flexible.
pub const FALLBACK_USD_BOB: f64 = 6.96;
const MIN_RATE: f64 = 5.0;
const MAX_RATE: f64 = 30.0;
const REFRESH_EVERY: Duration = Duration::from_secs(3 * 60 * 60);

/// Cotización vigente usada por el cotizador y los textos públicos.
#[derive(Clone, Debug)]
pub struct ExchangeRate {
    /// Bolivianos por dólar estadounidense.
    pub usd_bob: f64,
    /// Fecha publicada por el BCB, por ejemplo "30 de Noviembre 2026".
    pub date: Option<String>,
    /// `true` cuando el valor vino de una consulta exitosa al BCB.
    pub live: bool,
}

impl ExchangeRate {
    /// Valor con dos decimales y coma decimal: "11,90".
    pub fn label(&self) -> String {
        format_rate(self.usd_bob)
    }

    /// Frase lista para mostrar junto a los importes.
    pub fn note(&self) -> String {
        if !self.live {
            return format!(
                "tipo de cambio referencial: {} Bs/USD",
                self.label()
            );
        }

        match self.date.as_deref().map(str::trim) {
            Some(date) if !date.is_empty() => {
                format!("tipo de cambio oficial BCB: {} Bs/USD al {}", self.label(), date)
            }
            _ => format!("tipo de cambio oficial BCB: {} Bs/USD", self.label()),
        }
    }
}

static RATE: RwLock<ExchangeRate> = RwLock::new(ExchangeRate {
    usd_bob: FALLBACK_USD_BOB,
    date: None,
    live: false,
});

/// Copia de la cotización vigente (no bloquea la renderización).
pub fn current() -> ExchangeRate {
    match RATE.read() {
        Ok(guard) => guard.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    }
}

/// Bolivianos por dólar estadounidense.
pub fn usd_bob() -> f64 {
    current().usd_bob
}

/// Frase con la fuente y la fecha de la cotización.
pub fn note() -> String {
    current().note()
}

fn store(rate: f64, date: String) -> ExchangeRate {
    let snapshot = ExchangeRate {
        usd_bob: rate,
        date: Some(date),
        live: true,
    };

    match RATE.write() {
        Ok(mut guard) => *guard = snapshot.clone(),
        Err(poisoned) => *poisoned.into_inner() = snapshot.clone(),
    }

    snapshot
}

/// Consulta la página oficial del BCB y actualiza el valor en memoria.
pub async fn refresh() -> Result<ExchangeRate, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent(concat!("RENIU-Web/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|error| format!("cliente HTTP: {error}"))?;

    let mut last_error = String::from("sin respuesta del BCB");

    // Primero una ventana corta (el TCO es diario); si aún no hay datos
    // publicados se amplía a 30 días para tomar la última cotización.
    for days_back in [7_i64, 30] {
        let url = bcb_url(days_back);

        match client.get(&url).send().await {
            Ok(response) => {
                let status = response.status();

                if !status.is_success() {
                    last_error = format!("BCB respondió {status}");
                    continue;
                }

                match response.text().await {
                    Ok(body) => match parse_last_rate(&body) {
                        Some((rate, date)) => return Ok(store(rate, date)),
                        None => {
                            last_error = "la página del BCB no trae cotizaciones".to_string()
                        }
                    },
                    Err(error) => last_error = format!("lectura de respuesta: {error}"),
                }
            }
            Err(error) => last_error = format!("conexión con el BCB: {error}"),
        }
    }

    Err(last_error)
}

/// Se llama una vez al arrancar: obtiene la cotización y programa el refresco.
pub async fn init() {
    match refresh().await {
        Ok(rate) => tracing::info!(
            "Tipo de cambio BCB: {} Bs/USD al {}",
            rate.label(),
            rate.date.as_deref().unwrap_or("sin fecha")
        ),
        Err(error) => tracing::warn!(
            "No se pudo obtener el tipo de cambio del BCB; se usa {} Bs/USD: {error}",
            format_rate(usd_bob())
        ),
    }

    start_background_refresh();
}

/// Refresca la cotización cada tres horas sin bloquear el servidor.
pub fn start_background_refresh() {
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(REFRESH_EVERY);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        // El primer tick es inmediato y ya lo cubrió `init`.
        ticker.tick().await;

        loop {
            ticker.tick().await;

            match refresh().await {
                Ok(rate) => tracing::info!(
                    "Tipo de cambio BCB actualizado: {} Bs/USD al {}",
                    rate.label(),
                    rate.date.as_deref().unwrap_or("sin fecha")
                ),
                Err(error) => {
                    tracing::warn!("No se pudo actualizar el tipo de cambio del BCB: {error}")
                }
            }
        }
    });
}

fn bcb_url(days_back: i64) -> String {
    // Bolivia es UTC-4: usar la fecha local evita pedir un día futuro.
    let today = time::OffsetDateTime::now_utc() - time::Duration::hours(4);
    let start = today - time::Duration::days(days_back);

    format!(
        "{BCB_PERIODOS}?sdd={}&smm={}&saa={}&edd={}&emm={}&eaa={}&Button=Ver&qlist=1",
        start.day(),
        u8::from(start.month()),
        start.year(),
        today.day(),
        u8::from(today.month()),
        today.year()
    )
}

/// Devuelve la última fila de la tabla: (Bs por USD, fecha publicada).
fn parse_last_rate(html: &str) -> Option<(f64, String)> {
    const BS_MARK: &str = "<strong>Bs</strong>";
    let mut found = None;

    for (index, _) in html.match_indices("por 1 US$") {
        let before = &html[..index];
        let Some(bs_index) = before.rfind(BS_MARK) else {
            continue;
        };

        let number: String = before[bs_index + BS_MARK.len()..]
            .trim_start()
            .chars()
            .take_while(|ch| ch.is_ascii_digit() || *ch == ',' || *ch == '.')
            .collect();

        let Ok(rate) = number.replace(',', ".").parse::<f64>() else {
            continue;
        };

        if !(MIN_RATE..=MAX_RATE).contains(&rate) {
            continue;
        }

        let date = last_centered_text(&before[..bs_index]).unwrap_or_default();
        found = Some((rate, date));
    }

    found
}

fn last_centered_text(segment: &str) -> Option<String> {
    const OPEN: &str = "<div align=\"center\">";
    let start = segment.rfind(OPEN)? + OPEN.len();
    let rest = &segment[start..];
    let end = rest.find("</div>")?;
    let text = rest[..end].trim();

    (!text.is_empty()).then(|| text.to_string())
}

fn format_rate(rate: f64) -> String {
    format!("{rate:.2}").replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
        <tr class="listas-fila1">
            <td><div align="right">29</div></td>
            <td><div align="center">29 de Noviembre 2026</div></td>
            <td><div align="right"><strong>Bs</strong>11,90 por 1 US$&nbsp;&nbsp;&nbsp;</div></td>
        </tr>
        <tr class="listas-fila2">
            <td><div align="right">30</div></td>
            <td><div align="center">30 de Noviembre 2026</div></td>
            <td><div align="right"><strong>Bs</strong>11,92 por 1 US$&nbsp;&nbsp;&nbsp;</div></td>
        </tr>
    "#;

    #[test]
    fn parses_the_last_published_rate() {
        assert_eq!(
            parse_last_rate(SAMPLE),
            Some((11.92, "30 de Noviembre 2026".to_string()))
        );
    }

    #[test]
    fn ignores_pages_without_rates() {
        assert_eq!(parse_last_rate("<html><body>sin datos</body></html>"), None);
    }

    #[test]
    fn formats_the_rate_like_bolivian_currency() {
        assert_eq!(format_rate(11.9), "11,90");
    }
}
