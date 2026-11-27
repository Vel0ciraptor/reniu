// Motor Off-Grid
// Sistema autónomo: paneles + baterías + controlador MPPT

use serde::{Deserialize, Serialize};
use crate::{EnergyConsumption, SolarPanel, SolarResource, BaseCalculationResult};
use super::hybrid::Battery;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MpptController {
    pub name: String,
    pub max_pv_voltage_v: f64,
    pub max_charge_current_a: f64,
    pub battery_voltage_v: f64,  // 12, 24, 48
    pub efficiency_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OffGridInput {
    pub consumption: EnergyConsumption,
    pub peak_simultaneous_kw: f64,  // potencia simultánea máxima
    pub startup_power_kw: Option<f64>,
    pub solar_resource: SolarResource,
    pub panel: SolarPanel,
    pub battery: Battery,
    pub controller: MpptController,
    pub autonomy_days: f64,
    pub performance_ratio: f64,
    pub safety_factor: f64,
    pub has_backup_generator: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OffGridResult {
    pub base: BaseCalculationResult,
    // Baterías
    pub num_batteries: u32,
    pub total_battery_kwh: f64,
    pub actual_autonomy_days: f64,
    // Inversor/carga
    pub min_inverter_kva: f64,
    // Controlador
    pub num_controllers: u32,
    pub max_panel_voltage_ok: bool,
    // Resumen
    pub system_voltage_v: f64,
}

pub fn calculate(input: &OffGridInput) -> OffGridResult {
    let hsp = input.solar_resource.design_hsp;
    let pr = input.performance_ratio.clamp(0.5, 1.0);
    let sf = input.safety_factor.max(1.0);

    let dod = input.battery.max_dod_pct / 100.0;
    let eff = input.battery.round_trip_efficiency_pct / 100.0;

    // ─── Baterías ─────────────────────────────────────────────────────────────
    // Energía de autonomía requerida
    let required_energy = input.consumption.daily_kwh * input.autonomy_days * sf;
    let required_capacity = required_energy / (dod * eff);
    let num_batteries = (required_capacity / input.battery.usable_kwh()).ceil() as u32;
    let num_batteries = num_batteries.max(1);
    let total_battery_kwh = num_batteries as f64 * input.battery.nominal_capacity_kwh;
    let actual_autonomy = (total_battery_kwh * dod * eff) / (input.consumption.daily_kwh);

    // ─── Paneles solares ──────────────────────────────────────────────────────
    // Cargar baterías + consumo diario en horas de sol
    let charge_energy = total_battery_kwh * dod;
    let daily_target = input.consumption.daily_kwh + charge_energy / input.autonomy_days;
    let required_power_kwp = (daily_target * sf) / (hsp * pr);

    let panel_power_kwp = input.panel.power_wp / 1000.0;
    let num_panels = (required_power_kwp / panel_power_kwp).ceil() as u32;
    let installed_power_kwp = num_panels as f64 * panel_power_kwp;

    // ─── Controlador MPPT ─────────────────────────────────────────────────────
    let charge_current_needed = (installed_power_kwp * 1000.0) / input.controller.battery_voltage_v;
    let num_controllers = (charge_current_needed / input.controller.max_charge_current_a).ceil() as u32;
    let num_controllers = num_controllers.max(1);

    // Verificar tensión máxima de paneles
    // Paneles en serie: Voc_string ≤ Vmax_controller
    let max_series = (input.controller.max_pv_voltage_v / input.panel.voc_v).floor() as u32;
    let panels_per_string = max_series.max(1);
    let voc_string = input.panel.voc_v * panels_per_string as f64;
    let max_panel_voltage_ok = voc_string <= input.controller.max_pv_voltage_v;

    // ─── Inversor mínimo ──────────────────────────────────────────────────────
    let peak = input.startup_power_kw.unwrap_or(input.peak_simultaneous_kw);
    let min_inverter_kva = peak * sf * 1.2;

    let monthly_production: Vec<f64> = input.solar_resource.hsp_by_month
        .iter()
        .map(|hsp_m| installed_power_kwp * hsp_m * 30.0 * pr)
        .collect();
    let annual_production = monthly_production.iter().sum::<f64>();

    let mut warnings = Vec::new();
    if !max_panel_voltage_ok {
        warnings.push(format!(
            "Voc del string ({:.1}V) supera el límite del controlador ({:.1}V). Reducir paneles en serie.",
            voc_string, input.controller.max_pv_voltage_v
        ));
    }
    if !input.has_backup_generator && input.autonomy_days < 3.0 {
        warnings.push("Se recomienda al menos 3 días de autonomía o generador de respaldo para sistemas Off-Grid.".to_string());
    }

    OffGridResult {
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
        num_batteries,
        total_battery_kwh,
        actual_autonomy_days: actual_autonomy,
        min_inverter_kva,
        num_controllers,
        max_panel_voltage_ok,
        system_voltage_v: input.controller.battery_voltage_v,
    }
}

