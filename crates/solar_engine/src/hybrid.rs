// Motor Híbrido
// Incluye almacenamiento en baterías para cargas críticas y autonomía

use serde::{Deserialize, Serialize};
use crate::{BaseCalculationResult, EnergyConsumption, Inverter, SolarPanel, SolarResource};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Battery {
    pub name: String,
    pub nominal_capacity_kwh: f64,
    pub nominal_voltage_v: f64,
    pub max_dod_pct: f64,         // Profundidad de descarga máxima (ej: 80%)
    pub round_trip_efficiency_pct: f64,
    pub max_charge_rate_c: f64,
    pub max_discharge_rate_c: f64,
    pub chemistry: String,         // "LiFePO4", "AGM", etc.
}

impl Battery {
    /// Capacidad utilizable real
    pub fn usable_kwh(&self) -> f64 {
        self.nominal_capacity_kwh * (self.max_dod_pct / 100.0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridInput {
    pub consumption: EnergyConsumption,
    pub critical_loads_kwh_day: f64,  // energía de cargas críticas (autonomía)
    pub autonomy_hours: f64,
    pub solar_resource: SolarResource,
    pub panel: SolarPanel,
    pub inverter: Inverter,
    pub battery: Battery,
    pub num_batteries: Option<u32>,   // si se especifica cantidad fija
    pub performance_ratio: f64,
    pub safety_factor: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridResult {
    pub base: BaseCalculationResult,
    // Batería
    pub required_capacity_kwh: f64,
    pub num_batteries: u32,
    pub total_battery_kwh: f64,
    pub actual_autonomy_hours: f64,
    pub backup_power_kw: f64,
    pub charge_time_hours: f64,
    // Solar
    pub installed_power_kwp: f64,
    pub estimated_coverage_pct: f64,
}

pub fn calculate(input: &HybridInput) -> HybridResult {
    let hsp = input.solar_resource.design_hsp;
    let pr = input.performance_ratio.clamp(0.5, 1.0);
    let sf = input.safety_factor.max(1.0);

    // ─── Dimensionamiento de baterías ─────────────────────────────────────────
    // Energía de respaldo necesaria = cargas críticas × horas de autonomía / 24
    let backup_energy_kwh = input.critical_loads_kwh_day * (input.autonomy_hours / 24.0) * sf;
    
    // Capacidad real requerida considerando DoD y eficiencia
    let dod = input.battery.max_dod_pct / 100.0;
    let eff = input.battery.round_trip_efficiency_pct / 100.0;
    let required_capacity = backup_energy_kwh / (dod * eff);

    let num_batteries = match input.num_batteries {
        Some(n) => n,
        None => (required_capacity / input.battery.usable_kwh()).ceil() as u32,
    };
    let num_batteries = num_batteries.max(1);
    let total_battery_kwh = num_batteries as f64 * input.battery.nominal_capacity_kwh;
    let usable_kwh = num_batteries as f64 * input.battery.usable_kwh();

    let actual_autonomy = (usable_kwh * 24.0 * eff) / input.critical_loads_kwh_day;
    let backup_power_kw = input.critical_loads_kwh_day / 24.0 * 1.3; // factor de pico

    // ─── Dimensionamiento solar ───────────────────────────────────────────────
    // Cubrir consumo total + recargar baterías en un día
    let daily_target = input.consumption.daily_kwh + (usable_kwh * dod) / input.autonomy_hours * 24.0;
    let required_power_kwp = (daily_target * sf) / (hsp * pr);
    
    let panel_power_kwp = input.panel.power_wp / 1000.0;
    let num_panels = (required_power_kwp / panel_power_kwp).ceil() as u32;
    let installed_power_kwp = num_panels as f64 * panel_power_kwp;

    let monthly_production: Vec<f64> = input.solar_resource.hsp_by_month
        .iter()
        .map(|hsp_m| installed_power_kwp * hsp_m * 30.0 * pr)
        .collect();
    let annual_production = monthly_production.iter().sum::<f64>();
    let coverage_pct = (annual_production / input.consumption.annual_kwh * 100.0).min(200.0);

    // Tiempo de recarga desde solar (horas)
    let charge_time = (total_battery_kwh * dod) / (installed_power_kwp * pr);

    let mut warnings = Vec::new();
    if input.battery.chemistry == "AGM" && input.autonomy_hours > 48.0 {
        warnings.push("Para autonomías largas se recomienda química LiFePO4 por mayor ciclo de vida.".to_string());
    }

    HybridResult {
        base: BaseCalculationResult {
            total_panels: num_panels,
            installed_power_kwp,
            annual_production_kwh: annual_production,
            monthly_production_kwh: monthly_production,
            performance_ratio: pr,
            string_config: None,
            warnings,
            errors: vec![],
        },
        required_capacity_kwh: required_capacity,
        num_batteries,
        total_battery_kwh,
        actual_autonomy_hours: actual_autonomy,
        backup_power_kw,
        charge_time_hours: charge_time,
        installed_power_kwp,
        estimated_coverage_pct: coverage_pct,
    }
}

