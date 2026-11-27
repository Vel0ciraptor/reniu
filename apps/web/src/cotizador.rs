// RENIU Solar Platform — Cotizador público preliminar
// Dimensionamiento real con `reniu-solar-engine` y estimación económica referencial.
// No requiere PostgreSQL: todos los datos de entrada vienen de la URL y los
// componentes de referencia están definidos en este módulo.

use leptos::*;
use leptos_router::{use_query_map, ParamsMap};
use reniu_solar_engine::{
    hybrid, off_grid, on_grid, EnergyConsumption, Inverter, SolarPanel, SolarResource,
};

const PANEL_WP: f64 = 550.0;
const BATTERY_KWH: f64 = 5.12;
const USD_BOB: f64 = 6.96;
const TARIFA_BS_KWH: f64 = 1.00;

pub const DEPARTAMENTOS: [&str; 9] = [
    "Santa Cruz",
    "La Paz",
    "Cochabamba",
    "Oruro",
    "Potosí",
    "Chuquisaca",
    "Tarija",
    "Beni",
    "Pando",
];

// ─── Componentes de referencia ───────────────────────────────────────────────

fn panel() -> SolarPanel {
    SolarPanel {
        name: "Panel monocristalino 550 W".into(),
        power_wp: PANEL_WP,
        voc_v: 49.8,
        vmp_v: 41.9,
        isc_a: 13.9,
        imp_a: 13.1,
        temp_coeff_pmax: -0.35,
        efficiency_pct: 21.3,
        width_m: 1.134,
        height_m: 2.278,
    }
}

fn inverter_for(estimated_kwp: f64) -> Inverter {
    if estimated_kwp <= 6.0 {
        Inverter {
            name: "Inversor 5 kW".into(),
            rated_power_w: 5_000.0,
            max_dc_power_w: 6_500.0,
            mppt_min_v: 150.0,
            mppt_max_v: 550.0,
            max_input_current_a: 26.0,
            max_input_voltage_v: 600.0,
            efficiency_pct: 97.6,
            num_mppt: 2,
            max_strings_per_mppt: 1,
            output_voltage_v: 220.0,
            output_frequency_hz: 50.0,
        }
    } else if estimated_kwp <= 12.0 {
        Inverter {
            name: "Inversor 10 kW".into(),
            rated_power_w: 10_000.0,
            max_dc_power_w: 13_000.0,
            mppt_min_v: 200.0,
            mppt_max_v: 850.0,
            max_input_current_a: 26.0,
            max_input_voltage_v: 1_000.0,
            efficiency_pct: 98.0,
            num_mppt: 2,
            max_strings_per_mppt: 2,
            output_voltage_v: 220.0,
            output_frequency_hz: 50.0,
        }
    } else {
        Inverter {
            name: "Inversor 30 kW".into(),
            rated_power_w: 30_000.0,
            max_dc_power_w: 39_000.0,
            mppt_min_v: 200.0,
            mppt_max_v: 1_000.0,
            max_input_current_a: 60.0,
            max_input_voltage_v: 1_100.0,
            efficiency_pct: 98.2,
            num_mppt: 4,
            max_strings_per_mppt: 2,
            output_voltage_v: 220.0,
            output_frequency_hz: 50.0,
        }
    }
}

fn battery() -> hybrid::Battery {
    hybrid::Battery {
        name: "Batería LiFePO4 5,12 kWh".into(),
        nominal_capacity_kwh: BATTERY_KWH,
        nominal_voltage_v: 51.2,
        max_dod_pct: 80.0,
        round_trip_efficiency_pct: 95.0,
        max_charge_rate_c: 0.5,
        max_discharge_rate_c: 1.0,
        chemistry: "LiFePO4".into(),
    }
}

fn mppt() -> off_grid::MpptController {
    off_grid::MpptController {
        name: "MPPT 150/60".into(),
        max_pv_voltage_v: 150.0,
        max_charge_current_a: 60.0,
        battery_voltage_v: 48.0,
        efficiency_pct: 98.0,
    }
}

/// Radiación solar referencial por departamento (kWh/m²/día).
/// Los valores se reemplazarán por la tabla `solar_resource_data` cuando se
/// carguen mediciones reales.
fn resource(departamento: &str) -> SolarResource {
    let (hsp, design_month): ([f64; 12], u8) = match departamento {
        "La Paz" => (
            [5.6, 5.5, 5.4, 5.1, 4.8, 4.6, 4.7, 5.0, 5.3, 5.5, 5.6, 5.6],
            6,
        ),
        "Cochabamba" => (
            [5.4, 5.3, 5.2, 5.0, 4.7, 4.5, 4.7, 5.1, 5.4, 5.6, 5.6, 5.5],
            6,
        ),
        "Oruro" => (
            [6.0, 5.9, 5.8, 5.6, 5.3, 5.1, 5.2, 5.5, 5.8, 6.1, 6.2, 6.1],
            6,
        ),
        "Potosí" => (
            [6.2, 6.1, 6.0, 5.8, 5.5, 5.3, 5.4, 5.7, 6.0, 6.3, 6.4, 6.3],
            6,
        ),
        "Chuquisaca" => (
            [5.4, 5.3, 5.2, 5.0, 4.7, 4.5, 4.7, 5.0, 5.3, 5.5, 5.6, 5.5],
            6,
        ),
        "Tarija" => (
            [5.3, 5.2, 5.1, 4.9, 4.6, 4.4, 4.6, 5.0, 5.3, 5.5, 5.6, 5.5],
            6,
        ),
        "Beni" => (
            [5.0, 4.9, 4.8, 4.6, 4.3, 4.1, 4.3, 4.7, 5.0, 5.2, 5.3, 5.2],
            6,
        ),
        "Pando" => (
            [4.9, 4.8, 4.7, 4.5, 4.2, 4.0, 4.2, 4.6, 4.9, 5.1, 5.2, 5.1],
            6,
        ),
        _ => (
            // Santa Cruz de la Sierra (valor por defecto)
            [5.5, 5.4, 5.2, 4.9, 4.5, 4.3, 4.6, 5.1, 5.4, 5.6, 5.7, 5.6],
            6,
        ),
    };

    SolarResource {
        department: departamento.to_string(),
        municipality: departamento.to_string(),
        hsp_by_month: hsp,
        design_month,
        design_hsp: hsp[(design_month - 1) as usize],
    }
}

// ─── Entrada del cotizador ───────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct QuickInput {
    pub sistema: String,
    pub departamento: String,
    pub consumo_kwh: f64,
    pub factura_bs: f64,
    pub cobertura_pct: f64,
    pub autonomia_h: f64,
}

impl QuickInput {
    pub fn from_map(map: &ParamsMap) -> Self {
        let get = |key: &str| {
            map.get(key)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };

        let sistema = get("sistema")
            .filter(|value| matches!(value.as_str(), "ongrid" | "hibrido" | "offgrid"))
            .unwrap_or_else(|| "ongrid".to_string());

        let departamento = get("departamento")
            .filter(|value| DEPARTAMENTOS.contains(&value.as_str()))
            .unwrap_or_else(|| "Santa Cruz".to_string());

        let consumo_kwh = get("consumo")
            .and_then(|value| parse_num(&value))
            .unwrap_or(0.0);
        let factura_bs = get("factura")
            .and_then(|value| parse_num(&value))
            .unwrap_or(0.0);

        let cobertura_pct = get("cobertura")
            .and_then(|value| parse_num(&value))
            .unwrap_or(100.0)
            .clamp(50.0, 150.0);

        let autonomia_h = get("autonomia")
            .and_then(|value| parse_num(&value))
            .unwrap_or(24.0)
            .clamp(12.0, 72.0);

        Self {
            sistema,
            departamento,
            consumo_kwh,
            factura_bs,
            cobertura_pct,
            autonomia_h,
        }
    }

    pub fn has_data(&self) -> bool {
        self.consumo_kwh > 0.0 || self.factura_bs > 0.0
    }

    pub fn system_key(&self) -> &str {
        self.sistema.as_str()
    }

    pub fn system_label(&self) -> &'static str {
        match self.sistema.as_str() {
            "hibrido" => "Sistema Híbrido (red + baterías)",
            "offgrid" => "Sistema Off-Grid (aislado)",
            _ => "Sistema On-Grid (conectado a red)",
        }
    }

    /// Consumo mensual en kWh. Si solo se ingresó el monto de la factura,
    /// se estima con una tarifa referencial de 1,00 Bs/kWh.
    pub fn monthly_kwh(&self) -> f64 {
        if self.consumo_kwh > 0.0 {
            self.consumo_kwh
        } else if self.factura_bs > 0.0 {
            self.factura_bs / TARIFA_BS_KWH
        } else {
            0.0
        }
    }

    /// Tarifa efectiva en USD/kWh (si se ingresaron consumo y factura).
    pub fn tariff_usd_kwh(&self) -> f64 {
        if self.consumo_kwh > 0.0 && self.factura_bs > 0.0 {
            (self.factura_bs / self.consumo_kwh) / USD_BOB
        } else {
            TARIFA_BS_KWH / USD_BOB
        }
    }

    fn consumo_value(&self) -> String {
        if self.consumo_kwh > 0.0 {
            fmt_num(self.consumo_kwh, 0)
        } else {
            String::new()
        }
    }

    fn factura_value(&self) -> String {
        if self.factura_bs > 0.0 {
            fmt_num(self.factura_bs, 0)
        } else {
            String::new()
        }
    }
}

fn parse_num(value: &str) -> Option<f64> {
    let cleaned = value.trim().replace(',', ".").replace(' ', "");
    cleaned
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite() && *number >= 0.0)
}

// ─── Resultado ───────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct QuickQuote {
    pub system_label: &'static str,
    pub kwp: f64,
    pub panels: u32,
    pub inverter_kw: f64,
    pub inverter_label: &'static str,
    pub batteries: u32,
    pub battery_kwh: f64,
    pub controllers: u32,
    pub monthly_production_kwh: f64,
    pub annual_production_kwh: f64,
    pub coverage_pct: f64,
    pub area_m2: f64,
    pub investment_low_usd: f64,
    pub investment_high_usd: f64,
    pub annual_savings_usd: f64,
    pub savings_label: &'static str,
    pub savings_note: Option<&'static str>,
    pub payback_years: f64,
    pub co2_tons_year: f64,
    pub autonomy_detail: String,
    pub string_detail: Option<String>,
    pub warnings: Vec<String>,
}

pub fn calculate(input: &QuickInput) -> Option<QuickQuote> {
    let monthly_kwh = input.monthly_kwh();
    if monthly_kwh <= 0.0 {
        return None;
    }

    let daily_kwh = monthly_kwh / 30.0;
    let annual_kwh = monthly_kwh * 12.0;
    let consumption = EnergyConsumption {
        daily_kwh,
        monthly_kwh,
        annual_kwh,
        peak_demand_kw: Some((daily_kwh / 24.0 * 3.0).max(0.5)),
    };

    let solar_resource = resource(&input.departamento);
    let panel = panel();
    let panel_area = panel.area_m2();
    let performance_ratio = 0.80;
    let coverage = input.cobertura_pct / 100.0;

    // Primera estimación para elegir el inversor antes de calcular strings.
    let estimated_kwp = (daily_kwh * coverage) / (solar_resource.design_hsp * performance_ratio);
    let inverter = inverter_for(estimated_kwp);
    let inverter_kw = inverter.rated_power_w / 1000.0;

    let (
        kwp,
        panels,
        off_grid_kva,
        batteries,
        battery_kwh,
        controllers,
        annual_production_kwh,
        coverage_pct,
        autonomy_detail,
        string_detail,
        warnings,
    ) = match input.system_key() {
        "hibrido" => {
            let result = hybrid::calculate(&hybrid::HybridInput {
                consumption,
                // Se respalda el 60 % del consumo diario como cargas críticas.
                critical_loads_kwh_day: daily_kwh * 0.6,
                autonomy_hours: input.autonomia_h,
                solar_resource,
                panel,
                inverter,
                battery: battery(),
                num_batteries: None,
                performance_ratio,
                safety_factor: 1.05,
            });

            (
                result.installed_power_kwp,
                result.base.total_panels,
                0.0,
                result.num_batteries,
                result.total_battery_kwh,
                0,
                result.base.annual_production_kwh,
                result.estimated_coverage_pct,
                format!("{:.0} h de respaldo para cargas críticas", result.actual_autonomy_hours),
                None,
                result.base.warnings,
            )
        }
        "offgrid" => {
            let autonomy_days = (input.autonomia_h / 24.0).clamp(1.0, 3.0);
            let peak_kw = (daily_kwh / 24.0 * 4.0).max(1.5);
            let result = off_grid::calculate(&off_grid::OffGridInput {
                consumption,
                peak_simultaneous_kw: peak_kw,
                startup_power_kw: Some(peak_kw * 1.5),
                solar_resource,
                panel,
                battery: battery(),
                controller: mppt(),
                autonomy_days,
                performance_ratio: 0.78,
                safety_factor: 1.1,
                has_backup_generator: false,
            });

            (
                result.base.installed_power_kwp,
                result.base.total_panels,
                result.min_inverter_kva,
                result.num_batteries,
                result.total_battery_kwh,
                result.num_controllers,
                result.base.annual_production_kwh,
                (result.base.annual_production_kwh / annual_kwh * 100.0).min(200.0),
                format!("{:.1} días de autonomía", result.actual_autonomy_days),
                None,
                result.base.warnings,
            )
        }
        _ => {
            let result = on_grid::calculate(&on_grid::OnGridInput {
                consumption,
                solar_resource,
                panel,
                inverter,
                performance_ratio,
                safety_factor: 1.0,
                coverage_target: coverage,
            });

            let mut warnings = result.base.warnings;
            let string_detail = result.base.string_config.as_ref().map(|config| {
                if config.num_strings <= 1 {
                    format!("{} paneles en 1 string", result.base.total_panels)
                } else {
                    format!(
                        "{} strings de hasta {} paneles",
                        config.num_strings, config.panels_per_string
                    )
                }
            });
            if let Some(config) = &result.base.string_config {
                if !config.is_compatible {
                    warnings.extend(config.compatibility_notes.clone());
                }
            }

            (
                result.base.installed_power_kwp,
                result.base.total_panels,
                0.0,
                0,
                0.0,
                0,
                result.base.annual_production_kwh,
                result.estimated_coverage_pct,
                String::new(),
                string_detail,
                warnings,
            )
        }
    };

    let (inverter_kw, inverter_label) = if off_grid_kva > 0.0 {
        (off_grid_kva, "kVA de inversor")
    } else {
        (inverter_kw, "kW de inversor")
    };

    // ─── Estimación económica referencial (USD) ─────────────────────────────
    // Precios de referencia instalados. El presupuesto final se confirma tras
    // validación técnica y visita.
    let (usd_per_kwp, battery_usd_kwh) = match input.system_key() {
        "hibrido" => (1_250.0, 230.0),
        "offgrid" => (1_450.0, 250.0),
        _ => (1_050.0, 0.0),
    };
    let investment_mid = kwp * usd_per_kwp + battery_kwh * battery_usd_kwh;
    let investment_low_usd = investment_mid * 0.90;
    let investment_high_usd = investment_mid * 1.12;

    // En off-grid no existe ahorro frente a la red: se compara con el costo
    // referencial de generar con diésel (~0,30 USD/kWh).
    let (annual_savings_usd, savings_label, savings_note) = if input.system_key() == "offgrid" {
        (
            annual_kwh * 0.30,
            "ahorro vs. generación diésel",
            Some("En sistemas aislados el ahorro se compara con generación diésel, no con la red eléctrica."),
        )
    } else {
        let tariff_usd_kwh = input.tariff_usd_kwh();
        let displaced_kwh = annual_production_kwh.min(annual_kwh).max(0.0);
        (
            displaced_kwh * tariff_usd_kwh,
            "ahorro estimado por año",
            None,
        )
    };
    let payback_years = if annual_savings_usd > 0.0 {
        ((investment_low_usd + investment_high_usd) / 2.0) / annual_savings_usd
    } else {
        0.0
    };

    Some(QuickQuote {
        system_label: input.system_label(),
        kwp,
        panels,
        inverter_kw,
        inverter_label,
        batteries,
        battery_kwh,
        controllers,
        monthly_production_kwh: annual_production_kwh / 12.0,
        annual_production_kwh,
        coverage_pct,
        area_m2: panels as f64 * panel_area,
        investment_low_usd,
        investment_high_usd,
        annual_savings_usd,
        savings_label,
        savings_note,
        payback_years,
        co2_tons_year: annual_production_kwh * 0.0004,
        autonomy_detail,
        string_detail,
        warnings,
    })
}

// ─── Formato numérico (es-BO) ────────────────────────────────────────────────

fn fmt_num(value: f64, decimals: usize) -> String {
    let raw = format!("{:.*}", decimals, value);
    let (integer, decimal) = match raw.split_once('.') {
        Some((integer, decimal)) => (integer.to_string(), Some(decimal.to_string())),
        None => (raw, None),
    };

    let (sign, digits) = if let Some(stripped) = integer.strip_prefix('-') {
        ("-", stripped)
    } else {
        ("", integer.as_str())
    };

    let mut grouped = String::new();
    let chars: Vec<char> = digits.chars().collect();
    for (index, character) in chars.iter().enumerate() {
        if index > 0 && (chars.len() - index) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(*character);
    }

    match decimal {
        Some(decimal) => format!("{sign}{grouped},{decimal}"),
        None => format!("{sign}{grouped}"),
    }
}

fn fmt_int(value: f64) -> String {
    fmt_num(value, 0)
}

fn fmt1(value: f64) -> String {
    fmt_num(value, 1)
}

fn fmt2(value: f64) -> String {
    fmt_num(value, 2)
}

// ─── Componente Leptos ───────────────────────────────────────────────────────

#[component]
pub fn CotizadorSection(
    #[prop(default = "/#cotizador")] action: &'static str,
) -> impl IntoView {
    let query = use_query_map();

    view! {
        <section id="cotizador" class="quote-section">
            <div class="container">
                <div class="quote-heading">
                    <span class="quote-kicker">"COTIZADOR SOLAR"</span>
                    <h2>"Calcula tu sistema en segundos"</h2>
                    <p>
                        "Estimación preliminar de potencia, equipos, inversión y ahorro. "
                        "Sin registro y sin compromiso."
                    </p>
                </div>

                {move || {
                    let input = query.with(|map| QuickInput::from_map(map));
                    let quote = calculate(&input);
                    let departamento_actual = input.departamento.clone();

                    view! {
                        <form method="get" action=action class="quote-form">
                            <div class="quote-field">
                                <label for="sistema">"Tipo de sistema"</label>
                                <select id="sistema" name="sistema">
                                    <option value="ongrid" selected=(input.system_key() == "ongrid")>
                                        "On-Grid (conectado a red)"
                                    </option>
                                    <option value="hibrido" selected=(input.system_key() == "hibrido")>
                                        "Híbrido (red + baterías)"
                                    </option>
                                    <option value="offgrid" selected=(input.system_key() == "offgrid")>
                                        "Off-Grid (aislado)"
                                    </option>
                                </select>
                            </div>

                            <div class="quote-field">
                                <label for="departamento">"Departamento"</label>
                                <select id="departamento" name="departamento">
                                    {DEPARTAMENTOS
                                        .iter()
                                        .map(|departamento| {
                                            view! {
                                                <option
                                                    value=(*departamento)
                                                    selected=(departamento_actual == *departamento)
                                                >
                                                    {*departamento}
                                                </option>
                                            }
                                        })
                                        .collect_view()}
                                </select>
                            </div>

                            <div class="quote-field">
                                <label for="consumo">"Consumo mensual (kWh)"</label>
                                <input
                                    id="consumo"
                                    name="consumo"
                                    type="number"
                                    min="1"
                                    step="1"
                                    placeholder="Ej: 450"
                                    value=input.consumo_value()
                                />
                            </div>

                            <div class="quote-field">
                                <label for="factura">"o Factura mensual (Bs)"</label>
                                <input
                                    id="factura"
                                    name="factura"
                                    type="number"
                                    min="0"
                                    step="1"
                                    placeholder="Ej: 450"
                                    value=input.factura_value()
                                />
                            </div>

                            <div class="quote-field">
                                <label for="cobertura">"Cobertura deseada"</label>
                                <select id="cobertura" name="cobertura">
                                    <option value="100" selected=(input.cobertura_pct >= 99.0)>
                                        "100 % del consumo"
                                    </option>
                                    <option value="80" selected=(input.cobertura_pct - 80.0).abs() < 1.0>
                                        "80 % del consumo"
                                    </option>
                                    <option value="60" selected=(input.cobertura_pct - 60.0).abs() < 1.0>
                                        "60 % del consumo"
                                    </option>
                                </select>
                            </div>

                            <div class="quote-field">
                                <label for="autonomia">"Respaldo / autonomía"</label>
                                <select id="autonomia" name="autonomia">
                                    <option value="12" selected=(input.autonomia_h - 12.0).abs() < 1.0>
                                        "12 horas"
                                    </option>
                                    <option value="24" selected=(input.autonomia_h - 24.0).abs() < 1.0>
                                        "24 horas"
                                    </option>
                                    <option value="48" selected=(input.autonomia_h - 48.0).abs() < 1.0>
                                        "48 horas"
                                    </option>
                                    <option value="72" selected=(input.autonomia_h - 72.0).abs() < 1.0>
                                        "72 horas (3 días)"
                                    </option>
                                </select>
                            </div>

                            <div class="quote-actions">
                                <button type="submit" class="btn-green">
                                    "Calcular mi sistema"
                                </button>
                                <span class="quote-hint">
                                    "Solo híbrido / off-grid usan el respaldo. "
                                    "Si no conoces los kWh, ingresa el monto de tu factura."
                                </span>
                            </div>
                        </form>

                        {quote.map(|quote| view! { <QuoteResult quote=quote/> })}
                    }
                }}

                <p class="quote-disclaimer">
                    "Los resultados son preliminares y referenciales. "
                    "El dimensionamiento definitivo y el presupuesto se confirman "
                    "con validación técnica y visita al sitio."
                </p>
            </div>
        </section>
    }
}

#[component]
fn QuoteResult(quote: QuickQuote) -> impl IntoView {
    let QuickQuote {
        system_label,
        kwp,
        panels,
        inverter_kw,
        inverter_label,
        batteries,
        battery_kwh,
        controllers,
        monthly_production_kwh,
        annual_production_kwh,
        coverage_pct,
        area_m2,
        investment_low_usd,
        investment_high_usd,
        annual_savings_usd,
        savings_label,
        savings_note,
        payback_years,
        co2_tons_year,
        autonomy_detail,
        string_detail,
        warnings,
    } = quote;

    let battery_metrics = (batteries > 0).then(|| {
        view! {
            <div class="quote-metric">
                <strong>{batteries}</strong>
                <span>{format!("baterías de {} kWh", fmt2(BATTERY_KWH))}</span>
            </div>
            <div class="quote-metric">
                <strong>{fmt1(battery_kwh)}</strong>
                <span>"kWh de almacenamiento"</span>
            </div>
        }
    });

    let controller_metric = (controllers > 0).then(|| {
        view! {
            <div class="quote-metric">
                <strong>{controllers}</strong>
                <span>"controladores MPPT"</span>
            </div>
        }
    });

    let string_note = string_detail.map(|detail| {
        view! {
            <p class="quote-detail">
                <strong>"Configuración de strings: "</strong>
                {detail}
            </p>
        }
    });

    let warning_block = (!warnings.is_empty()).then(|| {
        view! {
            <div class="quote-warnings">
                <strong>"Notas técnicas:"</strong>
                <ul>
                    {warnings
                        .into_iter()
                        .map(|warning| view! { <li>{warning}</li> })
                        .collect_view()}
                </ul>
            </div>
        }
    });

    view! {
        <div class="quote-result">
            <div class="quote-result-head">
                <div>
                    <span class="quote-kicker">"RESULTADO PRELIMINAR"</span>
                    <h3>{system_label}</h3>
                    {(!autonomy_detail.is_empty()).then(|| {
                        view! { <p class="quote-autonomy">{autonomy_detail.clone()}</p> }
                    })}
                </div>
                <div class="quote-power">
                    <strong>{fmt1(kwp)}</strong>
                    <span>"kWp recomendados"</span>
                </div>
            </div>

            <div class="quote-metrics">
                <div class="quote-metric">
                    <strong>{panels}</strong>
                    <span>{format!("paneles de {} W", fmt_int(PANEL_WP))}</span>
                </div>
                <div class="quote-metric">
                    <strong>{fmt1(inverter_kw)}</strong>
                    <span>{inverter_label}</span>
                </div>
                {battery_metrics}
                {controller_metric}
                <div class="quote-metric">
                    <strong>{fmt_int(monthly_production_kwh)}</strong>
                    <span>"kWh/mes de producción"</span>
                </div>
                <div class="quote-metric">
                    <strong>{format!("{} %", fmt_int(coverage_pct))}</strong>
                    <span>"cobertura del consumo"</span>
                </div>
                <div class="quote-metric">
                    <strong>{fmt1(area_m2)}</strong>
                    <span>"m² de paneles"</span>
                </div>
                <div class="quote-metric">
                    <strong>{format!("USD {} – {}", fmt_int(investment_low_usd), fmt_int(investment_high_usd))}</strong>
                    <span>"inversión estimada"</span>
                </div>
                <div class="quote-metric">
                    <strong>{format!("USD {}", fmt_int(annual_savings_usd))}</strong>
                    <span>{savings_label}</span>
                </div>
                <div class="quote-metric">
                    <strong>{format!("{} años", fmt1(payback_years))}</strong>
                    <span>"retorno simple de inversión"</span>
                </div>
                <div class="quote-metric">
                    <strong>{format!("{} t", fmt1(co2_tons_year))}</strong>
                    <span>"CO₂ evitado por año"</span>
                </div>
            </div>

            <div class="quote-result-body">
                <p class="quote-detail">
                    <strong>"Producción anual estimada: "</strong>
                    {format!("{} kWh", fmt_int(annual_production_kwh))}
                </p>
                {string_note}
                {savings_note.map(|note| {
                    view! { <p class="quote-detail quote-small">{note}</p> }
                })}
                {warning_block}

                <div class="quote-cta">
                    <a href="/contacto" class="btn-primary">
                        "Solicitar cotización formal"
                    </a>
                    <a
                        href="https://wa.me/59176382164?text=Hola%2C%20quiero%20una%20cotizaci%C3%B3n%20solar%20para%20mi%20proyecto."
                        target="_blank"
                        rel="noopener noreferrer"
                        class="btn-green"
                    >
                        "Consultar por WhatsApp"
                    </a>
                </div>

                <p class="quote-detail quote-small">
                    "Inversión referencial en USD (tipo de cambio referencial 6,96 Bs/USD). "
                    "No incluye adecuaciones especiales, trámites ni obra civil."
                </p>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_input() -> QuickInput {
        QuickInput {
            sistema: "ongrid".into(),
            departamento: "Santa Cruz".into(),
            consumo_kwh: 450.0,
            factura_bs: 0.0,
            cobertura_pct: 100.0,
            autonomia_h: 24.0,
        }
    }

    #[test]
    fn on_grid_quote_sizes_system_and_investment() {
        let quote = calculate(&sample_input()).expect("quote");
        assert!(quote.kwp > 3.0);
        assert!(quote.panels > 0);
        assert!(quote.investment_low_usd > 0.0);
        assert!(quote.annual_savings_usd > 0.0);
    }

    #[test]
    fn off_grid_quote_includes_batteries() {
        let mut input = sample_input();
        input.sistema = "offgrid".into();
        let quote = calculate(&input).expect("quote");
        assert!(quote.batteries > 0);
        assert!(quote.battery_kwh > 0.0);
        assert!(quote.controllers > 0);
    }

    #[test]
    fn bill_amount_is_converted_to_kwh() {
        let mut input = sample_input();
        input.consumo_kwh = 0.0;
        input.factura_bs = 450.0;
        assert!((input.monthly_kwh() - 450.0).abs() < 0.01);
        assert!(calculate(&input).is_some());
    }
}
