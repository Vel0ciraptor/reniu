// Verificación de compatibilidad eléctrica entre equipos

use serde::{Deserialize, Serialize};
use crate::{Inverter, SolarPanel};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityResult {
    pub is_compatible: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Verificar compatibilidad entre paneles e inversor
pub fn check_panel_inverter(
    panel: &SolarPanel,
    inverter: &Inverter,
    panels_per_string: u32,
    num_strings: u32,
) -> CompatibilityResult {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    let voc_string = panel.voc_v * panels_per_string as f64;
    let vmp_string = panel.vmp_v * panels_per_string as f64;
    let isc_parallel = panel.isc_a * num_strings as f64;
    let _imp_parallel = panel.imp_a * num_strings as f64;
    let total_power_wp = panel.power_wp * (panels_per_string * num_strings) as f64;

    // Tensión máxima DC
    if voc_string > inverter.max_input_voltage_v {
        errors.push(format!(
            "Voc del string ({:.1}V) supera el límite DC del inversor ({:.1}V)",
            voc_string, inverter.max_input_voltage_v
        ));
    }

    // Rango MPPT
    if vmp_string < inverter.mppt_min_v {
        errors.push(format!(
            "Vmp del string ({:.1}V) está por debajo del mínimo MPPT ({:.1}V)",
            vmp_string, inverter.mppt_min_v
        ));
    }
    if vmp_string > inverter.mppt_max_v {
        errors.push(format!(
            "Vmp del string ({:.1}V) supera el máximo MPPT ({:.1}V)",
            vmp_string, inverter.mppt_max_v
        ));
    }

    // Corriente máxima DC
    if isc_parallel > inverter.max_input_current_a {
        errors.push(format!(
            "Isc total ({:.1}A) supera la corriente máxima de entrada del inversor ({:.1}A)",
            isc_parallel, inverter.max_input_current_a
        ));
    }

    // Sobrecarga FV (máximo 130% del inversor es típicamente aceptable)
    let oversize_ratio = total_power_wp / inverter.rated_power_w;
    if oversize_ratio > 1.5 {
        warnings.push(format!(
            "La potencia FV ({:.1}kWp) supera 150% de la capacidad del inversor ({:.1}kW). Revisar.",
            total_power_wp / 1000.0, inverter.rated_power_w / 1000.0
        ));
    }

    // Número de strings vs entradas MPPT
    if num_strings > (inverter.num_mppt * inverter.max_strings_per_mppt) as u32 {
        warnings.push(format!(
            "El número de strings ({}) supera las entradas disponibles del inversor ({})",
            num_strings,
            inverter.num_mppt as u32 * inverter.max_strings_per_mppt as u32
        ));
    }

    CompatibilityResult {
        is_compatible: errors.is_empty(),
        errors,
        warnings,
    }
}

