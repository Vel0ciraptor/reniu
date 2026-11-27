// RENIU Solar Platform — Solar Engine
// Motor de dimensionamiento fotovoltaico: On-Grid, Híbrido, Off-Grid

use serde::{Deserialize, Serialize};

pub mod compatibility;
pub mod hybrid;
pub mod off_grid;
pub mod on_grid;

/// Datos de radiación solar para un sitio
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolarResource {
    pub department: String,
    pub municipality: String,
    pub hsp_by_month: [f64; 12], // kWh/m²/día para cada mes
    pub design_month: u8,         // mes más desfavorable (1-12)
    pub design_hsp: f64,          // HSP del mes de diseño
}

impl SolarResource {
    pub fn annual_average(&self) -> f64 {
        self.hsp_by_month.iter().sum::<f64>() / 12.0
    }
}

/// Consumo energético del proyecto
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnergyConsumption {
    pub daily_kwh: f64,
    pub monthly_kwh: f64,
    pub annual_kwh: f64,
    pub peak_demand_kw: Option<f64>,
}

/// Panel solar seleccionado para el cálculo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolarPanel {
    pub name: String,
    pub power_wp: f64,
    pub voc_v: f64,
    pub vmp_v: f64,
    pub isc_a: f64,
    pub imp_a: f64,
    pub temp_coeff_pmax: f64,
    pub efficiency_pct: f64,
    pub width_m: f64,
    pub height_m: f64,
}

impl SolarPanel {
    pub fn area_m2(&self) -> f64 {
        self.width_m * self.height_m
    }
}

/// Inversor seleccionado
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inverter {
    pub name: String,
    pub rated_power_w: f64,
    pub max_dc_power_w: f64,
    pub mppt_min_v: f64,
    pub mppt_max_v: f64,
    pub max_input_current_a: f64,
    pub max_input_voltage_v: f64,
    pub efficiency_pct: f64,
    pub num_mppt: u8,
    pub max_strings_per_mppt: u8,
    pub output_voltage_v: f64,
    pub output_frequency_hz: f64,
}

/// Resultado del cálculo de strings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StringConfiguration {
    pub panels_per_string: u32,
    pub num_strings: u32,
    pub total_panels: u32,
    pub string_voc_v: f64,
    pub string_vmp_v: f64,
    pub string_isc_a: f64,
    pub string_imp_a: f64,
    pub is_compatible: bool,
    pub compatibility_notes: Vec<String>,
}

/// Resultado común a todos los motores
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseCalculationResult {
    pub total_panels: u32,
    pub installed_power_kwp: f64,
    pub annual_production_kwh: f64,
    pub monthly_production_kwh: Vec<f64>,
    pub performance_ratio: f64,
    pub string_config: Option<StringConfiguration>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_resource() -> SolarResource {
        SolarResource {
            department: "Santa Cruz".into(),
            municipality: "Santa Cruz de la Sierra".into(),
            hsp_by_month: [5.5, 5.4, 5.2, 4.9, 4.5, 4.3, 4.6, 5.1, 5.4, 5.6, 5.7, 5.6],
            design_month: 6,
            design_hsp: 4.3,
        }
    }

    fn sample_panel() -> SolarPanel {
        SolarPanel {
            name: "Panel Test 550W".into(),
            power_wp: 550.0,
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

    fn sample_inverter() -> Inverter {
        Inverter {
            name: "Inversor Test 5kW".into(),
            rated_power_w: 5000.0,
            max_dc_power_w: 6500.0,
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
    }

    #[test]
    fn on_grid_calculation_produces_valid_sizing_and_strings() {
        let res = on_grid::calculate(&on_grid::OnGridInput {
            consumption: EnergyConsumption {
                daily_kwh: 15.0,
                monthly_kwh: 450.0,
                annual_kwh: 5400.0,
                peak_demand_kw: Some(4.0),
            },
            solar_resource: sample_resource(),
            panel: sample_panel(),
            inverter: sample_inverter(),
            performance_ratio: 0.80,
            safety_factor: 1.0,
            coverage_target: 1.0,
        });

        assert!(res.base.total_panels >= 8);
        assert!(res.base.installed_power_kwp > 4.0);
        assert!(res.base.string_config.as_ref().unwrap().is_compatible);
    }

    #[test]
    fn hybrid_calculation_sizes_batteries_and_panels() {
        let res = hybrid::calculate(&hybrid::HybridInput {
            consumption: EnergyConsumption {
                daily_kwh: 12.0,
                monthly_kwh: 360.0,
                annual_kwh: 4320.0,
                peak_demand_kw: Some(3.5),
            },
            critical_loads_kwh_day: 6.0,
            autonomy_hours: 24.0,
            solar_resource: sample_resource(),
            panel: sample_panel(),
            inverter: sample_inverter(),
            battery: hybrid::Battery {
                name: "Batería LiFePO4 5.12kWh".into(),
                nominal_capacity_kwh: 5.12,
                nominal_voltage_v: 51.2,
                max_dod_pct: 80.0,
                round_trip_efficiency_pct: 95.0,
                max_charge_rate_c: 0.5,
                max_discharge_rate_c: 1.0,
                chemistry: "LiFePO4".into(),
            },
            num_batteries: None,
            performance_ratio: 0.80,
            safety_factor: 1.05,
        });

        assert!(res.num_batteries >= 2);
        assert!(res.total_battery_kwh >= 10.0);
        assert!(res.base.total_panels > 0);
    }

    #[test]
    fn compatibility_blocks_overvoltage_strings() {
        let compat = compatibility::check_panel_inverter(&sample_panel(), &sample_inverter(), 14, 1);
        assert!(!compat.is_compatible);
        assert!(!compat.errors.is_empty());
    }

    #[test]
    fn off_grid_calculation_sizes_batteries_panels_and_mppt() {
        let res = off_grid::calculate(&off_grid::OffGridInput {
            consumption: EnergyConsumption {
                daily_kwh: 8.0,
                monthly_kwh: 240.0,
                annual_kwh: 2880.0,
                peak_demand_kw: Some(2.5),
            },
            peak_simultaneous_kw: 2.5,
            startup_power_kw: Some(3.5),
            solar_resource: sample_resource(),
            panel: sample_panel(),
            battery: hybrid::Battery {
                name: "LiFePO4 48V 5kWh".into(),
                nominal_capacity_kwh: 5.0,
                nominal_voltage_v: 48.0,
                max_dod_pct: 80.0,
                round_trip_efficiency_pct: 95.0,
                max_charge_rate_c: 0.5,
                max_discharge_rate_c: 1.0,
                chemistry: "LiFePO4".into(),
            },
            controller: off_grid::MpptController {
                name: "MPPT 150/60".into(),
                max_pv_voltage_v: 150.0,
                max_charge_current_a: 60.0,
                battery_voltage_v: 48.0,
                efficiency_pct: 98.0,
            },
            autonomy_days: 2.0,
            performance_ratio: 0.78,
            safety_factor: 1.1,
            has_backup_generator: false,
        });

        assert!(res.num_batteries >= 4);
        assert!(res.num_controllers >= 1);
        assert!(res.base.total_panels > 0);
        assert!(res.min_inverter_kva >= 4.0);
    }
}
