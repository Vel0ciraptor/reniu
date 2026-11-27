// Motor On-Grid
// Fórmula: Potencia FV = Energía objetivo / (HSP × días × PR)

use serde::{Deserialize, Serialize};
use crate::{BaseCalculationResult, EnergyConsumption, Inverter, SolarPanel, SolarResource, StringConfiguration};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnGridInput {
    pub consumption: EnergyConsumption,
    pub solar_resource: SolarResource,
    pub panel: SolarPanel,
    pub inverter: Inverter,
    /// Performance Ratio (típicamente 0.75-0.85)
    pub performance_ratio: f64,
    /// Factor de seguridad adicional (ej: 1.0 = sin factor extra)
    pub safety_factor: f64,
    /// Objetivo de cobertura (ej: 1.0 = 100% del consumo)
    pub coverage_target: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnGridResult {
    pub base: BaseCalculationResult,
    pub target_energy_kwh_day: f64,
    pub required_power_kwp: f64,
    pub estimated_coverage_pct: f64,
    pub estimated_self_consumption_pct: f64,
    pub estimated_surplus_kwh_year: f64,
    pub co2_avoided_ton_year: f64,
}

/// Calcular sistema On-Grid
/// 
/// Los resultados son auditables: todas las variables intermedias se incluyen.
pub fn calculate(input: &OnGridInput) -> OnGridResult {
    let hsp = input.solar_resource.design_hsp;
    let pr = input.performance_ratio.clamp(0.5, 1.0);
    let sf = input.safety_factor.max(1.0);
    let coverage = input.coverage_target.clamp(0.5, 1.5);

    // Energía objetivo por día (kWh/día)
    let target_energy = (input.consumption.daily_kwh * coverage * sf).max(0.1);

    // Potencia FV requerida (kWp)
    // Potencia FV = Energía objetivo / (HSP × PR)
    let required_power_kwp = target_energy / (hsp * pr);

    // Número de paneles
    let panel_power_kwp = input.panel.power_wp / 1000.0;
    let num_panels = (required_power_kwp / panel_power_kwp).ceil() as u32;
    let installed_power_kwp = num_panels as f64 * panel_power_kwp;

    // Producción mensual y anual
    let monthly_production: Vec<f64> = input.solar_resource.hsp_by_month
        .iter()
        .map(|hsp_m| installed_power_kwp * hsp_m * 30.0 * pr)
        .collect();
    let annual_production = monthly_production.iter().sum::<f64>();

    // Cobertura estimada
    let coverage_pct = (annual_production / input.consumption.annual_kwh * 100.0).min(200.0);

    // Autoconsumo (asumimos 70% de lo generado si <100% cobertura, 100% si mayor)
    let self_consumption_pct = if coverage_pct <= 100.0 { coverage_pct } else { 100.0 };
    let surplus_kwh = (annual_production - input.consumption.annual_kwh).max(0.0);

    // CO2 evitado (factor Bolivia: ~0.4 kg CO2/kWh)
    let co2_avoided = annual_production * 0.0004; // ton CO2

    // Configuración de strings
    let string_config = calculate_strings(&input.panel, &input.inverter, num_panels);

    let mut warnings = Vec::new();
    if installed_power_kwp > input.inverter.max_dc_power_w / 1000.0 * 1.3 {
        warnings.push("La potencia FV supera el límite DC del inversor. Considerar inversor de mayor capacidad.".to_string());
    }

    OnGridResult {
        base: BaseCalculationResult {
            total_panels: num_panels,
            installed_power_kwp,
            annual_production_kwh: annual_production,
            monthly_production_kwh: monthly_production,
            performance_ratio: pr,
            string_config: Some(string_config),
            warnings,
            errors: vec![],
        },
        target_energy_kwh_day: target_energy,
        required_power_kwp,
        estimated_coverage_pct: coverage_pct,
        estimated_self_consumption_pct: self_consumption_pct,
        estimated_surplus_kwh_year: surplus_kwh,
        co2_avoided_ton_year: co2_avoided,
    }
}

fn calculate_strings(panel: &SolarPanel, inverter: &Inverter, total_panels: u32) -> StringConfiguration {
    // Calcular paneles por string basado en límites MPPT del inversor
    // Voc_string ≤ Vmax_input_inverter
    let max_panels_voc = (inverter.max_input_voltage_v / panel.voc_v).floor() as u32;
    // Vmp_string debe estar dentro del rango MPPT
    let max_panels_mppt = (inverter.mppt_max_v / panel.vmp_v).floor() as u32;
    let min_panels_mppt = (inverter.mppt_min_v / panel.vmp_v).ceil() as u32;

    let panels_per_string = max_panels_voc.min(max_panels_mppt).max(min_panels_mppt).max(1);
    let num_strings = (total_panels as f64 / panels_per_string as f64).ceil() as u32;
    let total = panels_per_string * num_strings;

    let string_voc = panel.voc_v * panels_per_string as f64;
    let string_vmp = panel.vmp_v * panels_per_string as f64;
    let string_isc = panel.isc_a;
    let string_imp = panel.imp_a;

    let mut notes = Vec::new();
    let is_compatible = string_voc <= inverter.max_input_voltage_v
        && string_vmp >= inverter.mppt_min_v
        && string_vmp <= inverter.mppt_max_v;

    if !is_compatible {
        if string_voc > inverter.max_input_voltage_v {
            notes.push(format!("Voc del string ({:.1}V) supera el máximo del inversor ({:.1}V)", string_voc, inverter.max_input_voltage_v));
        }
        if string_vmp < inverter.mppt_min_v {
            notes.push(format!("Vmp del string ({:.1}V) está por debajo del mínimo MPPT ({:.1}V)", string_vmp, inverter.mppt_min_v));
        }
        if string_vmp > inverter.mppt_max_v {
            notes.push(format!("Vmp del string ({:.1}V) supera el máximo MPPT ({:.1}V)", string_vmp, inverter.mppt_max_v));
        }
    }

    StringConfiguration {
        panels_per_string,
        num_strings,
        total_panels: total,
        string_voc_v: string_voc,
        string_vmp_v: string_vmp,
        string_isc_a: string_isc,
        string_imp_a: string_imp,
        is_compatible,
        compatibility_notes: notes,
    }
}

