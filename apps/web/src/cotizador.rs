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
const BATTERY_DOD_PCT: f64 = 80.0;
const BATTERY_EFF_PCT: f64 = 95.0;
/// Tarifa residencial referencial en Bolivia (Bs/kWh).
const TARIFA_BS_KWH_DEFAULT: f64 = 0.75;
/// El promedio se calcula con 12 meses como mínimo y hasta 13 para mayor precisión.
const MESES_MIN: usize = 12;
const MESES_MAX: usize = 13;
const DIESEL_USD_KWH: f64 = 0.30;
const CO2_TON_PER_KWH: f64 = 0.0004;
/// En sistemas híbridos se respalda este porcentaje del consumo diario.
const CRITICAL_LOAD_SHARE: f64 = 0.6;

/// Bolivianos por dólar según la cotización oficial vigente del BCB.
#[cfg(feature = "ssr")]
fn usd_bob() -> f64 {
    crate::exchange_rate::usd_bob()
}

#[cfg(not(feature = "ssr"))]
fn usd_bob() -> f64 {
    6.96
}

/// Texto con la fuente y la fecha de la cotización.
#[cfg(feature = "ssr")]
fn fx_note() -> String {
    crate::exchange_rate::note()
}

#[cfg(not(feature = "ssr"))]
fn fx_note() -> String {
    "tipo de cambio referencial: 6,96 Bs/USD".to_string()
}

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
        max_dod_pct: BATTERY_DOD_PCT,
        round_trip_efficiency_pct: BATTERY_EFF_PCT,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsumoUnidad {
    Kwh,
    Bs,
}

impl ConsumoUnidad {
    fn from_key(key: &str) -> Self {
        if key.eq_ignore_ascii_case("bs") {
            ConsumoUnidad::Bs
        } else {
            ConsumoUnidad::Kwh
        }
    }

    fn key(self) -> &'static str {
        match self {
            ConsumoUnidad::Kwh => "kwh",
            ConsumoUnidad::Bs => "bs",
        }
    }

    fn label(self) -> &'static str {
        match self {
            ConsumoUnidad::Kwh => "kWh",
            ConsumoUnidad::Bs => "Bs",
        }
    }
}

#[derive(Clone, Debug)]
pub struct QuickInput {
    pub sistema: String,
    pub departamento: String,
    /// Consumos de los últimos 13 meses (los vacíos se guardan como `None`).
    pub meses: [Option<f64>; MESES_MAX],
    pub unidad: ConsumoUnidad,
    pub tarifa_bs_kwh: f64,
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

        let unidad = ConsumoUnidad::from_key(&get("unidad").unwrap_or_else(|| "kwh".to_string()));

        let meses = std::array::from_fn(|index| {
            // Un mes con consumo 0 es un dato válido; vacío significa "no cargado".
            get(&format!("m{}", index + 1)).and_then(|value| parse_num(&value))
        });

        let tarifa_bs_kwh = get("tarifa")
            .and_then(|value| parse_num(&value))
            .unwrap_or(TARIFA_BS_KWH_DEFAULT)
            .clamp(0.5, 3.0);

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
            meses,
            unidad,
            tarifa_bs_kwh,
            cobertura_pct,
            autonomia_h,
        }
    }

    /// Valores ingresados, del mes más antiguo al más reciente.
    pub fn valores(&self) -> Vec<f64> {
        self.meses.iter().filter_map(|value| *value).collect()
    }

    pub fn months_used(&self) -> usize {
        self.meses.iter().filter(|value| value.is_some()).count()
    }

    pub fn has_data(&self) -> bool {
        self.months_used() >= MESES_MIN
    }

    pub fn system_key(&self) -> &str {
        self.sistema.as_str()
    }

    pub fn system_label(&self) -> &'static str {
        system_label(self.system_key())
    }

    /// Consumo mensual en kWh, calculado como el promedio de los meses
    /// ingresados. Si el cliente carga montos en Bs, se convierten con la
    /// tarifa referencial indicada.
    pub fn monthly_kwh(&self) -> f64 {
        let valores = self.valores();
        if valores.is_empty() {
            return 0.0;
        }

        let promedio = valores.iter().sum::<f64>() / valores.len() as f64;
        match self.unidad {
            ConsumoUnidad::Kwh => promedio,
            ConsumoUnidad::Bs => promedio / self.tarifa_bs_kwh,
        }
    }

    /// Promedio mensual en kWh de cada mes ingresado.
    pub fn monthly_values_kwh(&self) -> Vec<f64> {
        self.valores()
            .into_iter()
            .map(|value| match self.unidad {
                ConsumoUnidad::Kwh => value,
                ConsumoUnidad::Bs => value / self.tarifa_bs_kwh,
            })
            .collect()
    }

    /// Tarifa efectiva en USD/kWh.
    pub fn tariff_usd_kwh(&self) -> f64 {
        self.tarifa_bs_kwh / usd_bob()
    }

    fn month_value(&self, index: usize) -> String {
        self.meses
            .get(index)
            .and_then(|value| *value)
            .map(|value| value.to_string())
            .unwrap_or_default()
    }
}

fn parse_num(value: &str) -> Option<f64> {
    let cleaned = value.trim().replace(',', ".").replace(' ', "");
    cleaned
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite() && *number >= 0.0)
}

// ─── Dimensionamiento ────────────────────────────────────────────────────────

struct Sizing {
    key: &'static str,
    kwp: f64,
    panels: u32,
    inverter_kw: f64,
    inverter_label: &'static str,
    batteries: u32,
    battery_kwh: f64,
    controllers: u32,
    annual_production_kwh: f64,
    coverage_pct: f64,
    autonomy_hours: f64,
    autonomy_detail: String,
    string_detail: Option<String>,
    warnings: Vec<String>,
}

fn system_label(key: &str) -> &'static str {
    match key {
        "hibrido" => "Sistema Híbrido (red + baterías)",
        "offgrid" => "Sistema Off-Grid (aislado)",
        _ => "Sistema On-Grid (conectado a red)",
    }
}

fn size_system(input: &QuickInput, key: &str, monthly_kwh: f64) -> Sizing {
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
    let performance_ratio = 0.80;
    let coverage = input.cobertura_pct / 100.0;

    // Primera estimación para elegir el inversor antes de calcular strings.
    let estimated_kwp = (daily_kwh * coverage) / (solar_resource.design_hsp * performance_ratio);
    let inverter = inverter_for(estimated_kwp);
    let inverter_kw = inverter.rated_power_w / 1000.0;

    match key {
        "hibrido" => {
            let result = hybrid::calculate(&hybrid::HybridInput {
                consumption,
                // Se respalda el 60 % del consumo diario como cargas críticas.
                critical_loads_kwh_day: daily_kwh * CRITICAL_LOAD_SHARE,
                autonomy_hours: input.autonomia_h,
                solar_resource,
                panel,
                inverter,
                battery: battery(),
                num_batteries: None,
                performance_ratio,
                safety_factor: 1.05,
            });

            Sizing {
                key: "hibrido",
                kwp: result.installed_power_kwp,
                panels: result.base.total_panels,
                inverter_kw,
                inverter_label: "kW de inversor",
                batteries: result.num_batteries,
                battery_kwh: result.total_battery_kwh,
                controllers: 0,
                annual_production_kwh: result.base.annual_production_kwh,
                coverage_pct: result.estimated_coverage_pct,
                autonomy_hours: result.actual_autonomy_hours,
                autonomy_detail: format!(
                    "{:.0} h de respaldo para cargas críticas",
                    result.actual_autonomy_hours
                ),
                string_detail: None,
                warnings: result.base.warnings,
            }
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

            let coverage_pct = (result.base.annual_production_kwh / annual_kwh * 100.0).min(200.0);

            Sizing {
                key: "offgrid",
                kwp: result.base.installed_power_kwp,
                panels: result.base.total_panels,
                inverter_kw: result.min_inverter_kva,
                inverter_label: "kVA de inversor",
                batteries: result.num_batteries,
                battery_kwh: result.total_battery_kwh,
                controllers: result.num_controllers,
                annual_production_kwh: result.base.annual_production_kwh,
                coverage_pct,
                autonomy_hours: result.actual_autonomy_days * 24.0,
                autonomy_detail: format!(
                    "{:.1} días ({:.0} h) de autonomía",
                    result.actual_autonomy_days,
                    result.actual_autonomy_days * 24.0
                ),
                string_detail: None,
                warnings: result.base.warnings,
            }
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

            Sizing {
                key: "ongrid",
                kwp: result.base.installed_power_kwp,
                panels: result.base.total_panels,
                inverter_kw,
                inverter_label: "kW de inversor",
                batteries: 0,
                battery_kwh: 0.0,
                controllers: 0,
                annual_production_kwh: result.base.annual_production_kwh,
                coverage_pct: result.estimated_coverage_pct,
                autonomy_hours: 0.0,
                autonomy_detail: String::new(),
                string_detail,
                warnings,
            }
        }
    }
}

// ─── Economía ────────────────────────────────────────────────────────────────

/// Precios referenciales instalados: USD por kWp y USD por kWh de batería.
fn rates(key: &str) -> (f64, f64) {
    match key {
        "hibrido" => (1_250.0, 230.0),
        "offgrid" => (1_450.0, 250.0),
        _ => (1_050.0, 0.0),
    }
}

fn annual_savings(input: &QuickInput, key: &str, annual_production_kwh: f64) -> f64 {
    let annual_consumption = input.monthly_kwh() * 12.0;
    if key == "offgrid" {
        // En off-grid no existe ahorro frente a la red: se compara con el costo
        // referencial de generar con diésel (~0,30 USD/kWh).
        annual_consumption * DIESEL_USD_KWH
    } else {
        let displaced_kwh = annual_production_kwh.min(annual_consumption).max(0.0);
        displaced_kwh * input.tariff_usd_kwh()
    }
}

// ─── Resultado ───────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct ComparisonRow {
    pub key: &'static str,
    pub label: &'static str,
    pub panels: u32,
    pub kwp: f64,
    pub batteries: u32,
    pub battery_kwh: f64,
    pub autonomy_hours: f64,
    pub investment_low_usd: f64,
    pub investment_high_usd: f64,
    pub annual_savings_usd: f64,
    pub payback_years: f64,
}

#[derive(Clone, Debug)]
pub struct QuickQuote {
    pub system_key: &'static str,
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
    pub annual_consumption_kwh: f64,
    pub months_used: usize,
    pub average_kwh: f64,
    pub min_kwh: f64,
    pub max_kwh: f64,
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
    pub autonomy_hours: f64,
    pub string_detail: Option<String>,
    pub warnings: Vec<String>,
    pub tariff_usd_kwh: f64,
    pub usd_per_kwp: f64,
    pub battery_usd_kwh: f64,
    pub panel_wp: f64,
    pub panel_area_m2: f64,
    pub critical_kwh_day: f64,
    pub daily_kwh: f64,
    pub comparison: Vec<ComparisonRow>,
}

pub fn calculate(input: &QuickInput) -> Option<QuickQuote> {
    // Se exigen al menos 12 meses de consumo para un promedio representativo.
    if !input.has_data() {
        return None;
    }

    let monthly_kwh = input.monthly_kwh();
    if monthly_kwh <= 0.0 {
        return None;
    }

    let valores_kwh = input.monthly_values_kwh();
    let average_kwh = valores_kwh.iter().sum::<f64>() / valores_kwh.len() as f64;
    let min_kwh = valores_kwh.iter().cloned().fold(f64::INFINITY, f64::min);
    let max_kwh = valores_kwh.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

    let daily_kwh = monthly_kwh / 30.0;
    let annual_kwh = monthly_kwh * 12.0;

    let sizing = size_system(input, input.system_key(), monthly_kwh);

    // ─── Estimación económica referencial (USD) ─────────────────────────────
    // Precios de referencia instalados. El presupuesto final se confirma tras
    // validación técnica y visita.
    let (usd_per_kwp, battery_usd_kwh) = rates(sizing.key);
    let investment_mid = sizing.kwp * usd_per_kwp + sizing.battery_kwh * battery_usd_kwh;
    let investment_low_usd = investment_mid * 0.90;
    let investment_high_usd = investment_mid * 1.12;

    let annual_savings_usd = annual_savings(input, sizing.key, sizing.annual_production_kwh);
    let payback_years = if annual_savings_usd > 0.0 {
        ((investment_low_usd + investment_high_usd) / 2.0) / annual_savings_usd
    } else {
        0.0
    };

    let (savings_label, savings_note) = if sizing.key == "offgrid" {
        (
            "ahorro vs. generación diésel",
            Some("En sistemas aislados el ahorro se compara con generación diésel, no con la red eléctrica."),
        )
    } else {
        ("ahorro estimado por año", None)
    };

    // Comparativa de los tres sistemas con el mismo consumo y autonomía.
    let comparison = ["ongrid", "hibrido", "offgrid"]
        .into_iter()
        .map(|key| {
            let row = size_system(input, key, monthly_kwh);
            let (row_usd_per_kwp, row_battery_usd_kwh) = rates(key);
            let mid = row.kwp * row_usd_per_kwp + row.battery_kwh * row_battery_usd_kwh;
            let low = mid * 0.90;
            let high = mid * 1.12;
            let row_savings = annual_savings(input, key, row.annual_production_kwh);
            let row_payback = if row_savings > 0.0 {
                ((low + high) / 2.0) / row_savings
            } else {
                0.0
            };

            ComparisonRow {
                key: row.key,
                label: system_label(row.key),
                panels: row.panels,
                kwp: row.kwp,
                batteries: row.batteries,
                battery_kwh: row.battery_kwh,
                autonomy_hours: row.autonomy_hours,
                investment_low_usd: low,
                investment_high_usd: high,
                annual_savings_usd: row_savings,
                payback_years: row_payback,
            }
        })
        .collect();

    Some(QuickQuote {
        system_key: sizing.key,
        system_label: input.system_label(),
        kwp: sizing.kwp,
        panels: sizing.panels,
        inverter_kw: sizing.inverter_kw,
        inverter_label: sizing.inverter_label,
        batteries: sizing.batteries,
        battery_kwh: sizing.battery_kwh,
        controllers: sizing.controllers,
        monthly_production_kwh: sizing.annual_production_kwh / 12.0,
        annual_production_kwh: sizing.annual_production_kwh,
        annual_consumption_kwh: annual_kwh,
        months_used: valores_kwh.len(),
        average_kwh,
        min_kwh,
        max_kwh,
        coverage_pct: sizing.coverage_pct,
        area_m2: sizing.panels as f64 * panel().area_m2(),
        investment_low_usd,
        investment_high_usd,
        annual_savings_usd,
        savings_label,
        savings_note,
        payback_years,
        co2_tons_year: sizing.annual_production_kwh * CO2_TON_PER_KWH,
        autonomy_detail: sizing.autonomy_detail,
        autonomy_hours: sizing.autonomy_hours,
        string_detail: sizing.string_detail,
        warnings: sizing.warnings,
        tariff_usd_kwh: input.tariff_usd_kwh(),
        usd_per_kwp,
        battery_usd_kwh,
        panel_wp: PANEL_WP,
        panel_area_m2: panel().area_m2(),
        critical_kwh_day: daily_kwh * CRITICAL_LOAD_SHARE,
        daily_kwh,
        comparison,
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

fn autonomy_short(key: &str, hours: f64) -> String {
    if hours <= 0.0 {
        "—".to_string()
    } else if key == "offgrid" {
        format!("{} días", fmt1(hours / 24.0))
    } else {
        format!("{} h", fmt_int(hours))
    }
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
                    let quote_ready = quote.is_some();
                    let meses_ingresados = input.months_used();
                    let departamento_actual = input.departamento.clone();

                    view! {
                        <form method="get" action=action class="quote-form">
                            <div class="quote-field">
                                <label for="sistema">"Tipo de sistema"</label>
                                <select id="sistema" name="sistema">
                                    <option value="ongrid" selected=input.system_key() == "ongrid">
                                        "On-Grid (conectado a red)"
                                    </option>
                                    <option value="hibrido" selected=input.system_key() == "hibrido">
                                        "Híbrido (red + baterías)"
                                    </option>
                                    <option value="offgrid" selected=input.system_key() == "offgrid">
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
                                                    value=*departamento
                                                    selected=departamento_actual == *departamento
                                                >
                                                    {*departamento}
                                                </option>
                                            }
                                        })
                                        .collect_view()}
                                </select>
                            </div>

                            <fieldset class="quote-months">
                                <legend>
                                    "Consumos mensuales (mínimo 12 meses)"
                                </legend>
                                <p class="quote-hint">
                                    "Carga el consumo de tus últimas 12 o 13 facturas, del mes más antiguo "
                                    "al más reciente. Menos de 12 meses no genera cálculo: el promedio "
                                    "mensual necesita un año completo para ser representativo."
                                </p>

                                <div class="months-toolbar">
                                    <div class="quote-field">
                                        <label for="unidad">"Unidad de los consumos"</label>
                                        <select id="unidad" name="unidad">
                                            <option
                                                value="kwh"
                                                selected=input.unidad.key() == "kwh"
                                            >
                                                "kWh (recomendado)"
                                            </option>
                                            <option value="bs" selected=input.unidad.key() == "bs">
                                                "Monto facturado (Bs)"
                                            </option>
                                        </select>
                                    </div>
                                    <div class="quote-field">
                                        <label for="tarifa">"Tarifa referencial (Bs/kWh)"</label>
                                        <input
                                            id="tarifa"
                                            name="tarifa"
                                            type="number"
                                            min="0.5"
                                            max="3"
                                            step="0.01"
                                            value=format!("{:.2}", input.tarifa_bs_kwh)
                                        />
                                    </div>
                                </div>

                                <div class="months-grid">
                                    {(0..MESES_MAX)
                                        .map(|index| {
                                            view! {
                                                <div class="quote-field month-field">
                                                    <label for=format!("m{}", index + 1)>
                                                        {format!("Mes {}", index + 1)}
                                                    </label>
                                                    <input
                                                        id=format!("m{}", index + 1)
                                                        name=format!("m{}", index + 1)
                                                        type="number"
                                                        min="0"
                                                        step="0.1"
                                                        placeholder="—"
                                                        value=input.month_value(index)
                                                    />
                                                </div>
                                            }
                                        })
                                        .collect_view()}
                                </div>

                                <p class="months-status">
                                    {format!(
                                        "{} de {} meses mínimos cargados (en {}).",
                                        input.months_used(),
                                        MESES_MIN,
                                        input.unidad.label()
                                    )}
                                </p>
                            </fieldset>

                            <div class="quote-field">
                                <label for="cobertura">"Cobertura deseada"</label>
                                <select id="cobertura" name="cobertura">
                                    <option value="100" selected=input.cobertura_pct >= 99.0>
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

                        {(!quote_ready && meses_ingresados > 0).then(|| {
                            view! {
                                <div class="quote-warnings quote-validation">
                                    {if meses_ingresados < MESES_MIN {
                                        view! {
                                            <strong>"Faltan meses de consumo: "</strong>
                                            {format!(
                                                "cargaste {} de {} meses mínimos. Completa al menos 12 para calcular tu sistema.",
                                                meses_ingresados, MESES_MIN
                                            )}
                                        }.into_view()
                                    } else {
                                        view! {
                                            <strong>"Consumo inválido: "</strong>
                                            "el promedio mensual debe ser mayor a 0 kWh para calcular el sistema."
                                        }.into_view()
                                    }}
                                </div>
                            }
                        })}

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
        <script src="/js/cotizador.js"></script>
    }
}

#[component]
fn QuoteResult(quote: QuickQuote) -> impl IntoView {
    let QuickQuote {
        system_key,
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
        annual_consumption_kwh,
        months_used,
        average_kwh,
        min_kwh,
        max_kwh,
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
        autonomy_hours,
        string_detail,
        warnings,
        tariff_usd_kwh,
        usd_per_kwp,
        battery_usd_kwh,
        panel_wp,
        panel_area_m2,
        critical_kwh_day,
        daily_kwh,
        comparison,
    } = quote;

    let is_storage = system_key != "ongrid";

    let battery_metrics = (batteries > 0).then(|| {
        view! {
            <div class="quote-metric">
                <strong data-bind="batteries">{batteries}</strong>
                <span>{format!("baterías de {} kWh", fmt2(BATTERY_KWH))}</span>
            </div>
            <div class="quote-metric">
                <strong data-bind="battery-kwh">{fmt1(battery_kwh)}</strong>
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

    // Fila de baterías del ajustador (solo híbrido / off-grid).
    let battery_adjuster = is_storage.then(|| {
        view! {
            <div class="adjuster-row">
                <div class="adjuster-label">
                    <strong>"Baterías"</strong>
                    <span>{format!("LiFePO4 {} kWh c/u", fmt2(BATTERY_KWH))}</span>
                </div>
                <div class="stepper">
                    <button
                        type="button"
                        class="stepper-btn"
                        data-step="batteries"
                        data-delta="-1"
                        aria-label="Quitar una batería"
                    >
                        "−"
                    </button>
                    <output id="qBatteriesValue" class="stepper-value">{batteries}</output>
                    <button
                        type="button"
                        class="stepper-btn"
                        data-step="batteries"
                        data-delta="1"
                        aria-label="Agregar una batería"
                    >
                        "+"
                    </button>
                </div>
                <span class="adjuster-effect" id="qBatteriesEffect">
                    "Autonomía actual: " {autonomy_short(system_key, autonomy_hours)}
                </span>
            </div>
        }
    });

    let battery_table_row = is_storage.then(|| {
        view! {
            <tr>
                <td>"Baterías"</td>
                <td>
                    <span data-bind="batteries">{batteries}</span>
                    " und"
                </td>
                <td>
                    <span data-bind="battery-kwh">{fmt1(battery_kwh)}</span>
                    " kWh totales (LiFePO4)"
                </td>
            </tr>
            <tr>
                <td>"Autonomía estimada"</td>
                <td>
                    <span data-bind="autonomy">
                        {autonomy_short(system_key, autonomy_hours)}
                    </span>
                </td>
                <td>
                    {if system_key == "hibrido" {
                        "Con cargas críticas (60 % del consumo diario)"
                    } else {
                        "Con el consumo diario completo"
                    }}
                </td>
            </tr>
        }
    });

    let comparison_rows = comparison
        .iter()
        .map(|row| {
            let current = row.key == system_key;
            view! {
                <tr class:is-current=current>
                    <td>
                        {row.label}
                        {current.then(|| view! { <span class="compare-current">" (tu sistema)"</span> })}
                    </td>
                    <td>{row.panels}</td>
                    <td>{format!("{} kWp", fmt1(row.kwp))}</td>
                    <td>
                        {if row.batteries > 0 {
                            format!("{} und / {} kWh", row.batteries, fmt1(row.battery_kwh))
                        } else {
                            "—".to_string()
                        }}
                    </td>
                    <td>{autonomy_short(row.key, row.autonomy_hours)}</td>
                    <td>{format!("USD {} – {}", fmt_int(row.investment_low_usd), fmt_int(row.investment_high_usd))}</td>
                    <td>{format!("{} años", fmt1(row.payback_years))}</td>
                </tr>
            }
        })
        .collect_view();

    view! {
        <div
            class="quote-result"
            id="quoteResult"
            data-mode=system_key
            data-panels=panels.to_string()
            data-batteries=batteries.to_string()
            data-panel-wp=format!("{:.2}", panel_wp)
            data-panel-area=format!("{:.4}", panel_area_m2)
            data-annual-production=format!("{:.4}", annual_production_kwh)
            data-annual-consumption=format!("{:.4}", annual_consumption_kwh)
            data-daily-kwh=format!("{:.4}", daily_kwh)
            data-critical-kwh-day=format!("{:.4}", critical_kwh_day)
            data-tariff-usd=format!("{:.6}", tariff_usd_kwh)
            data-usd-per-kwp=format!("{:.2}", usd_per_kwp)
            data-battery-usd-kwh=format!("{:.2}", battery_usd_kwh)
            data-battery-unit-kwh=format!("{:.4}", BATTERY_KWH)
            data-battery-dod=format!("{:.2}", BATTERY_DOD_PCT)
            data-battery-eff=format!("{:.2}", BATTERY_EFF_PCT)
            data-initial-autonomy=format!("{:.4}", autonomy_hours)
            data-co2-factor=format!("{:.6}", CO2_TON_PER_KWH)
        >
            <div class="quote-result-head">
                <div>
                    <span class="quote-kicker">"RESULTADO PRELIMINAR"</span>
                    <h3>{system_label}</h3>
                    {(!autonomy_detail.is_empty()).then(|| {
                        view! {
                            <p class="quote-autonomy" data-bind="autonomy">
                                {autonomy_detail}
                            </p>
                        }
                    })}
                </div>
                <div class="quote-power">
                    <strong data-bind="kwp">{fmt1(kwp)}</strong>
                    <span>"kWp recomendados"</span>
                </div>
            </div>

            <div class="quote-adjuster">
                <div class="adjuster-head">
                    <h4>"Ajusta tu sistema"</h4>
                    <p>
                        "Suma o quita paneles y baterías y mira el impacto inmediato "
                        "en producción, inversión, ROI y autonomía."
                    </p>
                </div>

                <div class="adjuster-row">
                    <div class="adjuster-label">
                        <strong>"Paneles solares"</strong>
                        <span>{format!("{} Wp c/u", fmt_int(panel_wp))}</span>
                    </div>
                    <div class="stepper">
                        <button
                            type="button"
                            class="stepper-btn"
                            data-step="panels"
                            data-delta="-1"
                            aria-label="Quitar un panel"
                        >
                            "−"
                        </button>
                        <output id="qPanelsValue" class="stepper-value">{panels}</output>
                        <button
                            type="button"
                            class="stepper-btn"
                            data-step="panels"
                            data-delta="1"
                            aria-label="Agregar un panel"
                        >
                            "+"
                        </button>
                    </div>
                    <span class="adjuster-effect" id="qPanelsEffect">
                        "Producción actual: " {format!("{} kWh/mes", fmt_int(monthly_production_kwh))}
                    </span>
                </div>

                {battery_adjuster}
            </div>

            <div class="quote-metrics">
                <div class="quote-metric">
                    <strong data-bind="panels">{panels}</strong>
                    <span>{format!("paneles de {} W", fmt_int(panel_wp))}</span>
                </div>
                <div class="quote-metric">
                    <strong>{fmt1(inverter_kw)}</strong>
                    <span>{inverter_label}</span>
                </div>
                {battery_metrics}
                {controller_metric}
                <div class="quote-metric">
                    <strong>{format!("{} kWh", fmt_int(average_kwh))}</strong>
                    <span>{format!("promedio de {} meses", months_used)}</span>
                </div>
                <div class="quote-metric">
                    <strong data-bind="production-month">{fmt_int(monthly_production_kwh)}</strong>
                    <span>"kWh/mes de producción"</span>
                </div>
                <div class="quote-metric">
                    <strong data-bind="coverage">{format!("{} %", fmt_int(coverage_pct))}</strong>
                    <span>"cobertura del consumo"</span>
                </div>
                <div class="quote-metric">
                    <strong data-bind="area">{fmt1(area_m2)}</strong>
                    <span>"m² de paneles"</span>
                </div>
                <div class="quote-metric">
                    <strong data-bind="investment">
                        {format!("USD {} – {}", fmt_int(investment_low_usd), fmt_int(investment_high_usd))}
                    </strong>
                    <span>"inversión estimada"</span>
                </div>
                <div class="quote-metric">
                    <strong data-bind="savings">{format!("USD {}", fmt_int(annual_savings_usd))}</strong>
                    <span>{savings_label}</span>
                </div>
                <div class="quote-metric">
                    <strong data-bind="payback">{format!("{} años", fmt1(payback_years))}</strong>
                    <span>"retorno de inversión (ROI)"</span>
                </div>
                <div class="quote-metric">
                    <strong data-bind="co2">{format!("{} t", fmt1(co2_tons_year))}</strong>
                    <span>"CO₂ evitado por año"</span>
                </div>
            </div>

            <div class="quote-result-body">
                <div class="quote-tables">
                    <table class="quote-table">
                        <caption>"Tabla de equipos"</caption>
                        <thead>
                            <tr>
                                <th>"Componente"</th>
                                <th>"Cantidad"</th>
                                <th>"Detalle"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td>"Paneles solares"</td>
                                <td>
                                    <span data-bind="panels">{panels}</span>
                                    " und"
                                </td>
                                <td>{format!("{} Wp monocristalino", fmt_int(panel_wp))}</td>
                            </tr>
                            <tr>
                                <td>"Potencia instalada"</td>
                                <td>
                                    <span data-bind="kwp">{fmt1(kwp)}</span>
                                    " kWp"
                                </td>
                                <td>
                                    "Área: "
                                    <span data-bind="area">{fmt1(area_m2)}</span>
                                    " m²"
                                </td>
                            </tr>
                            <tr>
                                <td>"Inversor"</td>
                                <td>
                                    <span>{fmt1(inverter_kw)}</span>
                                    " " {inverter_label}
                                </td>
                                <td>"Dimensionado para la potencia inicial"</td>
                            </tr>
                            {battery_table_row}
                            {(controllers > 0).then(|| {
                                view! {
                                    <tr>
                                        <td>"Controladores de carga"</td>
                                        <td>{controllers} " und"</td>
                                        <td>"MPPT 150/60 (48 V)"</td>
                                    </tr>
                                }
                            })}
                        </tbody>
                    </table>

                    <table class="quote-table">
                        <caption>"Tabla de retorno de inversión"</caption>
                        <thead>
                            <tr>
                                <th>"Concepto"</th>
                                <th>"Valor estimado"</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td>"Inversión estimada"</td>
                                <td data-bind="investment">
                                    {format!("USD {} – {}", fmt_int(investment_low_usd), fmt_int(investment_high_usd))}
                                </td>
                            </tr>
                            <tr>
                                <td>{savings_label}</td>
                                <td data-bind="savings">{format!("USD {}", fmt_int(annual_savings_usd))}</td>
                            </tr>
                            <tr>
                                <td>"Retorno de inversión (ROI)"</td>
                                <td data-bind="payback">{format!("{} años", fmt1(payback_years))}</td>
                            </tr>
                            <tr>
                                <td>"Producción mensual"</td>
                                <td data-bind="production-month">
                                    {format!("{} kWh", fmt_int(monthly_production_kwh))}
                                </td>
                            </tr>
                            <tr>
                                <td>"Cobertura del consumo"</td>
                                <td data-bind="coverage">{format!("{} %", fmt_int(coverage_pct))}</td>
                            </tr>
                            <tr>
                                <td>"CO₂ evitado por año"</td>
                                <td data-bind="co2">{format!("{} t", fmt1(co2_tons_year))}</td>
                            </tr>
                        </tbody>
                    </table>
                </div>

                <table class="quote-table quote-compare">
                    <caption>"Comparación de sistemas para tu consumo"</caption>
                    <thead>
                        <tr>
                            <th>"Sistema"</th>
                            <th>"Paneles"</th>
                            <th>"Potencia"</th>
                            <th>"Baterías"</th>
                            <th>"Autonomía"</th>
                            <th>"Inversión"</th>
                            <th>"ROI"</th>
                        </tr>
                    </thead>
                    <tbody>{comparison_rows}</tbody>
                </table>

                <p class="quote-detail">
                    <strong>"Base de consumo: "</strong>
                    {format!(
                        "promedio de {} meses (rango {} – {} kWh/mes).",
                        months_used,
                        fmt_int(min_kwh),
                        fmt_int(max_kwh)
                    )}
                </p>
                <p class="quote-detail quote-small">
                    {format!(
                        "Tarifa referencial aplicada: {} Bs/kWh. Puedes ajustarla en el formulario si tu factura usa otra tarifa.",
                        fmt2(tariff_usd_kwh * usd_bob())
                    )}
                </p>
                <p class="quote-detail">
                    <strong>"Producción anual estimada: "</strong>
                    {format!("{} kWh", fmt_int(annual_production_kwh))}
                </p>
                {string_note}
                {savings_note.map(|note| {
                    view! { <p class="quote-detail quote-small">{note}</p> }
                })}
                <p class="quote-detail quote-small">
                    "La comparación usa los mismos datos de consumo y autonomía; "
                    "los ajustes de paneles/baterías se reflejan en las tablas superiores, "
                    "no en la comparación."
                </p>
                {warning_block}

                <div class="quote-cta">
                    <a href="/contacto" class="btn-primary">
                        "Solicitar cotización formal"
                    </a>
                    <a
                        href="https://wa.me/59157519664?text=Hola%2C%20quiero%20una%20cotizaci%C3%B3n%20solar%20para%20mi%20proyecto."
                        target="_blank"
                        rel="noopener noreferrer"
                        class="btn-green"
                    >
                        "Consultar por WhatsApp"
                    </a>
                </div>

                <p class="quote-detail quote-small">
                    {format!(
                        "Inversión referencial en USD ({}). No incluye adecuaciones especiales, trámites ni obra civil.",
                        fx_note()
                    )}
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
            meses: [
                Some(420.0),
                Some(430.0),
                Some(440.0),
                Some(450.0),
                Some(460.0),
                Some(470.0),
                Some(480.0),
                Some(490.0),
                Some(500.0),
                Some(510.0),
                Some(520.0),
                Some(530.0),
                None,
            ],
            unidad: ConsumoUnidad::Kwh,
            tarifa_bs_kwh: 1.0,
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
        assert_eq!(quote.comparison.len(), 3);
        assert_eq!(quote.months_used, 12);
    }

    #[test]
    fn off_grid_quote_includes_batteries() {
        let mut input = sample_input();
        input.sistema = "offgrid".into();
        let quote = calculate(&input).expect("quote");
        assert!(quote.batteries > 0);
        assert!(quote.battery_kwh > 0.0);
        assert!(quote.controllers > 0);
        assert!(quote.autonomy_hours > 0.0);
    }

    #[test]
    fn hybrid_quote_reports_autonomy_hours() {
        let mut input = sample_input();
        input.sistema = "hibrido".into();
        let quote = calculate(&input).expect("quote");
        assert!(quote.batteries > 0);
        assert!(quote.autonomy_hours > 0.0);
    }

    #[test]
    fn requires_at_least_twelve_months() {
        let mut input = sample_input();
        input.meses[11] = None;
        assert_eq!(input.months_used(), 11);
        assert!(!input.has_data());
        assert!(calculate(&input).is_none());
    }

    #[test]
    fn accepts_thirteen_months() {
        let mut input = sample_input();
        input.meses[12] = Some(540.0);
        assert_eq!(input.months_used(), 13);
        assert!(calculate(&input).is_some());
    }

    #[test]
    fn bill_amounts_are_converted_to_kwh() {
        let mut input = sample_input();
        input.unidad = ConsumoUnidad::Bs;
        for index in 0..MESES_MIN {
            input.meses[index] = Some(500.0);
        }
        assert!((input.monthly_kwh() - 500.0).abs() < 0.01);
        assert!(calculate(&input).is_some());
    }

    #[test]
    fn five_hundred_bs_with_default_tariff_is_around_eight_years() {
        let mut input = sample_input();
        input.unidad = ConsumoUnidad::Bs;
        input.tarifa_bs_kwh = TARIFA_BS_KWH_DEFAULT;
        for index in 0..MESES_MIN {
            input.meses[index] = Some(500.0);
        }
        let quote = calculate(&input).expect("quote");
        assert!(
            quote.payback_years > 7.0 && quote.payback_years < 9.0,
            "ROI inesperado: {} años",
            quote.payback_years
        );
    }

    #[test]
    fn five_hundred_bs_bill_produces_positive_roi() {
        let mut input = sample_input();
        input.unidad = ConsumoUnidad::Bs;
        for index in 0..MESES_MIN {
            input.meses[index] = Some(500.0);
        }
        let quote = calculate(&input).expect("quote");
        assert!(quote.payback_years > 0.0);
        assert!(quote.payback_years < 20.0);
        assert!(quote.annual_consumption_kwh > 0.0);
    }
}
