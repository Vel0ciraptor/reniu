// RENIU Solar Platform — Cotizador Técnico-Comercial para Admin y Equipo
// Integra: ubicación exacta, m² netos/montaje, magnitud recolección diaria desde facturas,
// inventario (precio producto vs costo final), comparativa >=2 marcas, tarifa CRE adaptable
// y tipo de cambio fluctuante BCB.

use axum::{
    extract::{Extension, Path},
    http::StatusCode,
    response::{Html, IntoResponse, Json, Response},
};
use axum_extra::extract::CookieJar;
use reniu_database::DbPool;
use reniu_engineering::{validate_panel_and_inverter, TechnicalValidationOutcome};
use reniu_financial::{evaluate_financials, FinancialAssumptions, FinancialInput, FinancialResult, ScenarioKind};
use reniu_pricing::calculate_margin_breakdown;
use reniu_solar_engine::{
    hybrid, off_grid, on_grid, EnergyConsumption, Inverter, SolarPanel, SolarResource,
};
use rust_decimal::prelude::FromPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::Row;
use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;

use crate::access::{
    forbidden_json, redirect_cotizador, redirect_login, resolve_access, unauthorized_json,
    AccessContext,
};
use crate::cre_tariffs::{
    compute_monthly_cre_savings, estimate_kwh_from_bill_bs, CreTariffProfile,
};
use crate::inventory::{load_inventory, InventoryItem};

// ─── Radiación solar por departamento y municipios de Santa Cruz ──────────────

pub fn solar_resource_for(department: &str, municipality: &str) -> SolarResource {
    let key = municipality.trim().to_lowercase();
    let (hsp, design_month): ([f64; 12], u8) = match key.as_str() {
        "santa cruz de la sierra" | "santa cruz" | "cotoca" | "la guardia" | "porongo" => {
            ([5.5, 5.4, 5.2, 4.9, 4.5, 4.3, 4.6, 5.1, 5.4, 5.6, 5.7, 5.6], 6)
        }
        "montero" | "warnes" | "portachuelo" | "mineros" => {
            ([5.4, 5.3, 5.1, 4.8, 4.4, 4.2, 4.5, 5.0, 5.3, 5.5, 5.6, 5.5], 6)
        }
        "camiri" | "charagua" | "boyoibe" | "villamontes" => {
            ([5.7, 5.6, 5.3, 4.9, 4.5, 4.3, 4.6, 5.2, 5.5, 5.8, 5.9, 5.8], 6)
        }
        "san ignacio de velasco" | "concepción" | "san josé de chiquitos" | "roboré" => {
            ([5.3, 5.2, 5.1, 4.8, 4.5, 4.3, 4.6, 5.1, 5.4, 5.5, 5.6, 5.4], 6)
        }
        "samaipata" | "vallegrande" | "mairana" => {
            ([5.2, 5.1, 5.0, 4.8, 4.5, 4.4, 4.6, 5.0, 5.3, 5.5, 5.5, 5.3], 6)
        }
        _ => match department {
            "La Paz" => ([5.6, 5.5, 5.4, 5.1, 4.8, 4.6, 4.7, 5.0, 5.3, 5.5, 5.6, 5.6], 6),
            "Cochabamba" => ([5.4, 5.3, 5.2, 5.0, 4.7, 4.5, 4.7, 5.1, 5.4, 5.6, 5.6, 5.5], 6),
            "Oruro" => ([6.0, 5.9, 5.8, 5.6, 5.3, 5.1, 5.2, 5.5, 5.8, 6.1, 6.2, 6.1], 6),
            "Potosí" => ([6.2, 6.1, 6.0, 5.8, 5.5, 5.3, 5.4, 5.7, 6.0, 6.3, 6.4, 6.3], 6),
            "Chuquisaca" => ([5.4, 5.3, 5.2, 5.0, 4.7, 4.5, 4.7, 5.0, 5.3, 5.5, 5.6, 5.5], 6),
            "Tarija" => ([5.3, 5.2, 5.1, 4.9, 4.6, 4.4, 4.6, 5.0, 5.3, 5.5, 5.6, 5.5], 6),
            "Beni" => ([5.0, 4.9, 4.8, 4.6, 4.3, 4.1, 4.3, 4.7, 5.0, 5.2, 5.3, 5.2], 6),
            "Pando" => ([4.9, 4.8, 4.7, 4.5, 4.2, 4.0, 4.2, 4.6, 4.9, 5.1, 5.2, 5.1], 6),
            _ => ([5.5, 5.4, 5.2, 4.9, 4.5, 4.3, 4.6, 5.1, 5.4, 5.6, 5.7, 5.6], 6),
        },
    };

    SolarResource {
        department: department.to_string(),
        municipality: if municipality.trim().is_empty() {
            department.to_string()
        } else {
            municipality.trim().to_string()
        },
        hsp_by_month: hsp,
        design_month,
        design_hsp: hsp[(design_month - 1) as usize],
    }
}

// ─── Payloads & Response DTOs ─────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct SiteLocationInput {
    pub client_name: String,
    pub project_name: String,
    pub department: String,
    pub municipality: String,
    pub address: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub property_type: String,
    pub roof_type: String,
    pub tilt_deg: f64,
    pub azimuth_deg: f64,
    pub available_area_m2: f64,
    pub mounting_spacing_factor: f64,
}

#[derive(Debug, Deserialize)]
pub struct BrandOptionInput {
    pub label: String,
    pub panel_id: String,
    pub inverter_id: String,
    pub battery_id: Option<String>,
    pub extra_bos_usd: f64,
    pub labor_usd: f64,
    pub override_panels: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct AdminQuoteRequest {
    pub site: SiteLocationInput,
    pub system_type: String, // "on_grid" | "hybrid" | "off_grid"
    pub unit: String,        // "kwh" | "bs"
    pub monthly_bills: Vec<f64>,
    pub peak_demand_kw: f64,
    pub coverage_pct: f64,
    pub performance_ratio: f64,
    pub autonomy_hours: f64,
    pub cre_profile: CreTariffProfile,
    /// Si es None, usa el TCO en vivo del BCB
    pub custom_usd_bob: Option<f64>,
    pub options: Vec<BrandOptionInput>,
}

#[derive(Debug, Serialize)]
pub struct EfficiencyStage {
    pub label: String,
    pub factor_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct TechnicalRoadmap {
    pub google_maps_url: String,
    pub roof_type: String,
    pub tilt_deg: f64,
    pub azimuth_deg: f64,
    pub panels_per_string: u32,
    pub num_strings: u32,
    pub string_voc_v: f64,
    pub string_vmp_v: f64,
    pub string_isc_a: f64,
    pub validation: TechnicalValidationOutcome,
    pub mounting_checklist: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct BrandQuoteComparison {
    pub label: String,
    pub panel_brand: String,
    pub panel_model: String,
    pub inverter_brand: String,
    pub inverter_model: String,
    pub battery_brand_model: Option<String>,
    pub num_panels: u32,
    pub num_inverters: u32,
    pub num_batteries: u32,
    pub installed_kwp: f64,
    pub battery_kwh: f64,
    pub net_panel_area_m2: f64,
    pub mounting_area_m2: f64,
    pub fits_available_area: bool,
    pub panel_efficiency_pct: f64,
    pub effective_pr_pct: f64,
    pub daily_production_kwh: f64,
    pub monthly_production_kwh: f64,
    pub annual_production_kwh: f64,
    pub monthly_production_series: Vec<f64>,
    pub efficiency_cascade: Vec<EfficiencyStage>,
    // Economía interna vs cliente
    pub product_cost_usd: f64,
    pub product_cost_bs: f64,
    pub final_price_usd: f64,
    pub final_price_bs: f64,
    pub profit_usd: f64,
    pub margin_pct: f64,
    pub markup_pct: f64,
    // CRE & ROI
    pub cre_bill_without_solar_bs: f64,
    pub cre_bill_with_solar_bs: f64,
    pub monthly_savings_bs: f64,
    pub monthly_savings_usd: f64,
    pub annual_savings_usd: f64,
    pub financial: FinancialResult,
    pub roadmap: TechnicalRoadmap,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct DailyCollectionSummary {
    pub months_count: usize,
    pub monthly_kwh_series: Vec<f64>,
    pub avg_monthly_kwh: f64,
    pub daily_consumption_kwh: f64,
    pub required_daily_collection_kwh: f64,
    pub required_kwp_reference: f64,
    pub hsp_design: f64,
    pub hsp_annual_avg: f64,
    pub hsp_by_month: [f64; 12],
}

// ─── Cálculo principal ────────────────────────────────────────────────────────

pub async fn calculate_admin_quote_handler(
    Extension(pool): Extension<Option<DbPool>>,
    jar: CookieJar,
    Json(req): Json<AdminQuoteRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let ctx = resolve_access(pool.as_ref(), &jar)
        .await
        .map_err(|_| unauthorized_json())?;
    if !ctx.can_quote {
        return Err(forbidden_json("Sin permiso para generar cotizaciones"));
    }

    if req.monthly_bills.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Debe ingresar al menos un mes de factura (recomendado 12 meses)"})),
        ));
    }
    if req.options.len() < 2 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Seleccione al menos 2 marcas/opciones del inventario para comparar"})),
        ));
    }

    let bcb = crate::exchange_rate::current();
    let usd_bob = req
        .custom_usd_bob
        .filter(|v| *v > 1.0 && *v < 100.0)
        .unwrap_or(bcb.usd_bob);

    let resource = solar_resource_for(&req.site.department, &req.site.municipality);
    let pr = req.performance_ratio.clamp(0.60, 0.92);
    let coverage = (req.coverage_pct / 100.0).clamp(0.30, 1.50);
    let spacing_factor = req.site.mounting_spacing_factor.clamp(1.0, 2.0);

    // Convertir facturas mensuales a kWh usando el perfil CRE si se ingresaron en Bs
    let monthly_kwh_series: Vec<f64> = req
        .monthly_bills
        .iter()
        .map(|val| {
            let v = val.max(0.0);
            if req.unit.eq_ignore_ascii_case("bs") {
                estimate_kwh_from_bill_bs(v, req.peak_demand_kw, &req.cre_profile)
            } else {
                v
            }
        })
        .collect();

    let avg_monthly_kwh =
        monthly_kwh_series.iter().sum::<f64>() / monthly_kwh_series.len().max(1) as f64;
    if avg_monthly_kwh <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "El consumo promedio debe ser mayor a 0 kWh"})),
        ));
    }

    let daily_consumption_kwh = avg_monthly_kwh / 30.0;
    let annual_consumption_kwh = avg_monthly_kwh * 12.0;
    let required_daily_collection_kwh = daily_consumption_kwh * coverage;
    let required_kwp_ref = required_daily_collection_kwh / (resource.design_hsp * pr);

    // Cargar inventario
    let inventory = load_inventory();
    let inv_map: HashMap<String, InventoryItem> =
        inventory.into_iter().map(|i| (i.id.clone(), i)).collect();

    let mut comparisons = Vec::with_capacity(req.options.len());

    for opt in &req.options {
        let panel_item = inv_map.get(&opt.panel_id).ok_or((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": format!("Panel no encontrado en inventario para '{}'", opt.label)})),
        ))?;
        let inv_item = inv_map.get(&opt.inverter_id).ok_or((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": format!("Inversor no encontrado en inventario para '{}'", opt.label)})),
        ))?;
        let batt_item = opt
            .battery_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .and_then(|id| inv_map.get(id));

        let panel_wp = panel_item.power_wp.unwrap_or(550.0).max(50.0);
        let width_m = panel_item.width_m.unwrap_or(1.134).max(0.3);
        let height_m = panel_item.height_m.unwrap_or(2.278).max(0.3);
        let eff_pct = panel_item.efficiency_pct.unwrap_or(21.2);
        let voc_v = panel_item.voc_v.unwrap_or(49.8);
        let vmp_v = panel_item.vmp_v.unwrap_or(41.9);
        let isc_a = panel_item.isc_a.unwrap_or(13.9);
        let imp_a = panel_item.imp_a.unwrap_or(13.1);

        let solar_panel = SolarPanel {
            name: format!("{} {}", panel_item.brand, panel_item.model),
            power_wp: panel_wp,
            voc_v,
            vmp_v,
            isc_a,
            imp_a,
            temp_coeff_pmax: -0.35,
            efficiency_pct: eff_pct,
            width_m,
            height_m,
        };

        let inv_kw = inv_item.rated_kw.unwrap_or(5.0).max(0.5);
        let solar_inverter = Inverter {
            name: format!("{} {}", inv_item.brand, inv_item.model),
            rated_power_w: inv_kw * 1000.0,
            max_dc_power_w: inv_item.max_dc_kw.unwrap_or(inv_kw * 1.3) * 1000.0,
            mppt_min_v: inv_item.mppt_min_v.unwrap_or(150.0),
            mppt_max_v: inv_item.mppt_max_v.unwrap_or(850.0),
            max_input_current_a: inv_item.max_input_a.unwrap_or(26.0),
            max_input_voltage_v: inv_item.max_input_v.unwrap_or(1000.0),
            efficiency_pct: inv_item.efficiency_pct.unwrap_or(97.6),
            num_mppt: 2,
            max_strings_per_mppt: 2,
            output_voltage_v: 220.0,
            output_frequency_hz: 50.0,
        };

        let consumption = EnergyConsumption {
            daily_kwh: daily_consumption_kwh,
            monthly_kwh: avg_monthly_kwh,
            annual_kwh: annual_consumption_kwh,
            peak_demand_kw: Some(req.peak_demand_kw.max(1.0)),
        };

        let mut warnings = Vec::new();
        let (calc_panels, num_batteries, battery_kwh, monthly_series, string_cfg) =
            match req.system_type.as_str() {
                "hybrid" => {
                    let b = batt_item.ok_or((
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": format!("Sistema híbrido requiere batería en '{}'", opt.label)})),
                    ))?;
                    let bat = hybrid::Battery {
                        name: format!("{} {}", b.brand, b.model),
                        nominal_capacity_kwh: b.capacity_kwh.unwrap_or(5.12),
                        nominal_voltage_v: b.voltage_v.unwrap_or(51.2),
                        max_dod_pct: b.dod_pct.unwrap_or(80.0),
                        round_trip_efficiency_pct: b.round_trip_eff_pct.unwrap_or(95.0),
                        max_charge_rate_c: 0.5,
                        max_discharge_rate_c: 1.0,
                        chemistry: "LiFePO4".into(),
                    };
                    let res = hybrid::calculate(&hybrid::HybridInput {
                        consumption,
                        critical_loads_kwh_day: daily_consumption_kwh * 0.6,
                        autonomy_hours: req.autonomy_hours.clamp(4.0, 120.0),
                        solar_resource: resource.clone(),
                        panel: solar_panel.clone(),
                        inverter: solar_inverter.clone(),
                        battery: bat,
                        num_batteries: None,
                        performance_ratio: pr,
                        safety_factor: 1.05,
                    });
                    warnings.extend(res.base.warnings);
                    (
                        res.base.total_panels,
                        res.num_batteries,
                        res.total_battery_kwh,
                        res.base.monthly_production_kwh,
                        None,
                    )
                }
                "off_grid" => {
                    let b = batt_item.ok_or((
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": format!("Sistema Off-Grid requiere batería en '{}'", opt.label)})),
                    ))?;
                    let bat = hybrid::Battery {
                        name: format!("{} {}", b.brand, b.model),
                        nominal_capacity_kwh: b.capacity_kwh.unwrap_or(5.12),
                        nominal_voltage_v: b.voltage_v.unwrap_or(51.2),
                        max_dod_pct: b.dod_pct.unwrap_or(80.0),
                        round_trip_efficiency_pct: b.round_trip_eff_pct.unwrap_or(95.0),
                        max_charge_rate_c: 0.5,
                        max_discharge_rate_c: 1.0,
                        chemistry: "LiFePO4".into(),
                    };
                    let res = off_grid::calculate(&off_grid::OffGridInput {
                        consumption,
                        peak_simultaneous_kw: req.peak_demand_kw.max(2.0),
                        startup_power_kw: Some(req.peak_demand_kw.max(2.0) * 1.4),
                        solar_resource: resource.clone(),
                        panel: solar_panel.clone(),
                        battery: bat,
                        controller: off_grid::MpptController {
                            name: "MPPT 150/60".into(),
                            max_pv_voltage_v: solar_inverter.max_input_voltage_v.min(250.0),
                            max_charge_current_a: 60.0,
                            battery_voltage_v: 48.0,
                            efficiency_pct: 98.0,
                        },
                        autonomy_days: (req.autonomy_hours / 24.0).clamp(1.0, 5.0),
                        performance_ratio: pr,
                        safety_factor: 1.10,
                        has_backup_generator: false,
                    });
                    warnings.extend(res.base.warnings);
                    (
                        res.base.total_panels,
                        res.num_batteries,
                        res.total_battery_kwh,
                        res.base.monthly_production_kwh,
                        None,
                    )
                }
                _ => {
                    let res = on_grid::calculate(&on_grid::OnGridInput {
                        consumption,
                        solar_resource: resource.clone(),
                        panel: solar_panel.clone(),
                        inverter: solar_inverter.clone(),
                        performance_ratio: pr,
                        safety_factor: 1.0,
                        coverage_target: coverage,
                    });
                    warnings.extend(res.base.warnings);
                    (
                        res.base.total_panels,
                        0,
                        0.0,
                        res.base.monthly_production_kwh,
                        res.base.string_config,
                    )
                }
            };

        let num_panels = opt.override_panels.filter(|p| *p > 0).unwrap_or(calc_panels);
        let installed_kwp = num_panels as f64 * (panel_wp / 1000.0);
        let num_inverters = ((installed_kwp / (inv_kw * 1.25)).ceil() as u32).max(1);

        // Si hubo override manual de paneles, re-escalar serie mensual proporcionalmente
        let monthly_prod_series: Vec<f64> = if num_panels != calc_panels && calc_panels > 0 {
            let ratio = num_panels as f64 / calc_panels as f64;
            monthly_series.into_iter().map(|m| m * ratio).collect()
        } else {
            monthly_series
        };

        let annual_production_kwh: f64 = monthly_prod_series.iter().sum();
        let monthly_production_kwh = annual_production_kwh / 12.0;
        let daily_production_kwh = annual_production_kwh / 360.0;

        // m² netos y m² de montaje requeridos
        let net_area_m2 = num_panels as f64 * solar_panel.area_m2();
        let mounting_area_m2 = net_area_m2 * spacing_factor;
        let fits_available_area =
            req.site.available_area_m2 <= 0.0 || mounting_area_m2 <= req.site.available_area_m2;
        if !fits_available_area {
            warnings.push(format!(
                "Área insuficiente: requiere {:.1} m² de montaje y el sitio dispone de {:.1} m².",
                mounting_area_m2, req.site.available_area_m2
            ));
        }

        // Strings & compatibilidad eléctrica por marca
        let (panels_per_string, num_strings) = match &string_cfg {
            Some(sc) => (sc.panels_per_string, sc.num_strings),
            None => {
                let max_p = (solar_inverter.max_input_voltage_v / voc_v).floor().max(1.0) as u32;
                let pps = max_p.min(num_panels).max(1);
                let ns = (num_panels as f64 / pps as f64).ceil() as u32;
                (pps, ns)
            }
        };
        let validation = validate_panel_and_inverter(
            &solar_panel,
            &solar_inverter,
            panels_per_string,
            num_strings,
        );

        // Costos: Precio del producto (interno) vs Costo final (cliente)
        let batt_cost_usd = batt_item
            .map(|b| b.product_price_usd(usd_bob) * num_batteries as f64)
            .unwrap_or(0.0);
        let batt_final_usd = batt_item
            .map(|b| b.final_cost_usd(usd_bob) * num_batteries as f64)
            .unwrap_or(0.0);

        let product_cost_usd = panel_item.product_price_usd(usd_bob) * num_panels as f64
            + inv_item.product_price_usd(usd_bob) * num_inverters as f64
            + batt_cost_usd
            + opt.extra_bos_usd.max(0.0);

        let final_price_usd = panel_item.final_cost_usd(usd_bob) * num_panels as f64
            + inv_item.final_cost_usd(usd_bob) * num_inverters as f64
            + batt_final_usd
            + opt.extra_bos_usd.max(0.0)
            + opt.labor_usd.max(0.0);

        let margin_dec = calculate_margin_breakdown(
            Decimal::from_f64(product_cost_usd).unwrap_or(Decimal::ZERO),
            Decimal::from_f64(final_price_usd).unwrap_or(Decimal::ZERO),
        )
        .ok();
        let (profit_usd, margin_pct, markup_pct) = margin_dec
            .map(|m| {
                (
                    m.profit_usd.to_string().parse::<f64>().unwrap_or(0.0),
                    m.margin_pct.to_string().parse::<f64>().unwrap_or(0.0),
                    m.markup_pct.to_string().parse::<f64>().unwrap_or(0.0),
                )
            })
            .unwrap_or((0.0, 0.0, 0.0));

        // Ahorro CRE real mes a mes
        let cre_sav = compute_monthly_cre_savings(
            avg_monthly_kwh,
            monthly_production_kwh,
            req.peak_demand_kw,
            &req.cre_profile,
        );
        let monthly_savings_usd = cre_sav.monthly_savings_bs / usd_bob;
        let annual_savings_usd = monthly_savings_usd * 12.0;

        // Análisis financiero a 25 años usando reniu_financial
        let eff_tariff_usd = if monthly_production_kwh > 0.0 {
            (cre_sav.monthly_savings_bs / usd_bob) / monthly_production_kwh
        } else {
            0.12
        };
        let fin = evaluate_financials(&FinancialInput {
            initial_investment_usd: final_price_usd.max(1.0),
            year1_production_kwh: annual_production_kwh,
            annual_consumption_kwh,
            assumptions: FinancialAssumptions {
                scenario: ScenarioKind::Expected,
                discount_rate_annual: 0.08,
                annual_degradation: 0.005,
                annual_tariff_escalation: 0.02,
                annual_maintenance_usd: final_price_usd * 0.008,
                self_consumption_ratio: (req.cre_profile.self_consumption_pct / 100.0).clamp(0.1, 1.0),
                grid_purchase_tariff_usd_kwh: eff_tariff_usd.max(0.05),
                export_tariff_usd_kwh: req.cre_profile.export_credit_bs_kwh / usd_bob,
                battery_replacement_year: if num_batteries > 0 { 12 } else { 0 },
                battery_replacement_cost_usd: batt_final_usd * 0.85,
                lifetime_years: 25,
            },
        })
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

        let inv_eff = solar_inverter.efficiency_pct;
        let cascade = vec![
            EfficiencyStage { label: "Eficiencia STC módulo".into(), factor_pct: round1(eff_pct) },
            EfficiencyStage { label: "Rendimiento térmico sitio".into(), factor_pct: 93.0 },
            EfficiencyStage { label: "Cableado DC/AC y suciedad".into(), factor_pct: 95.0 },
            EfficiencyStage { label: "Eficiencia inversor".into(), factor_pct: round1(inv_eff) },
            EfficiencyStage { label: "Performance Ratio neto (PR)".into(), factor_pct: round1(pr * 100.0) },
        ];

        let maps_url = match (req.site.latitude, req.site.longitude) {
            (Some(lat), Some(lng)) => format!("https://www.google.com/maps?q={lat:.6},{lng:.6}"),
            _ => format!(
                "https://www.google.com/maps/search/?api=1&query={},{}",
                req.site.address, req.site.municipality
            ),
        };

        let roadmap = TechnicalRoadmap {
            google_maps_url: maps_url,
            roof_type: req.site.roof_type.clone(),
            tilt_deg: req.site.tilt_deg,
            azimuth_deg: req.site.azimuth_deg,
            panels_per_string,
            num_strings,
            string_voc_v: round1(voc_v * panels_per_string as f64),
            string_vmp_v: round1(vmp_v * panels_per_string as f64),
            string_isc_a: round1(isc_a),
            validation,
            mounting_checklist: vec![
                format!("Verificar estructura para cubierta '{}', inclinación {}° y azimut {}°.", req.site.roof_type, req.site.tilt_deg, req.site.azimuth_deg),
                format!("Replanteo físico: reservar {:.1} m² netos ({:.1} m² con pasillos/montaje).", net_area_m2, mounting_area_m2),
                format!("Cableado solar DC en {} string(s) de {} paneles ({} {}).", num_strings, panels_per_string, panel_item.brand, panel_item.model),
                format!("Instalar {} inversor(es) {} {} con protecciones DC/AC y puesta a tierra.", num_inverters, inv_item.brand, inv_item.model),
                "Gestionar adecuación/medición bidireccional con CRE Santa Cruz según categoría tarifaria.".into(),
            ],
        };

        comparisons.push(BrandQuoteComparison {
            label: opt.label.clone(),
            panel_brand: panel_item.brand.clone(),
            panel_model: panel_item.model.clone(),
            inverter_brand: inv_item.brand.clone(),
            inverter_model: inv_item.model.clone(),
            battery_brand_model: batt_item.map(|b| format!("{} {}", b.brand, b.model)),
            num_panels,
            num_inverters,
            num_batteries,
            installed_kwp: round2(installed_kwp),
            battery_kwh: round2(battery_kwh),
            net_panel_area_m2: round2(net_area_m2),
            mounting_area_m2: round2(mounting_area_m2),
            fits_available_area,
            panel_efficiency_pct: round1(eff_pct),
            effective_pr_pct: round1(pr * 100.0),
            daily_production_kwh: round2(daily_production_kwh),
            monthly_production_kwh: round1(monthly_production_kwh),
            annual_production_kwh: round1(annual_production_kwh),
            monthly_production_series: monthly_prod_series.into_iter().map(round1).collect(),
            efficiency_cascade: cascade,
            product_cost_usd: round2(product_cost_usd),
            product_cost_bs: round2(product_cost_usd * usd_bob),
            final_price_usd: round2(final_price_usd),
            final_price_bs: round2(final_price_usd * usd_bob),
            profit_usd: round2(profit_usd),
            margin_pct: round2(margin_pct),
            markup_pct: round2(markup_pct),
            cre_bill_without_solar_bs: round2(cre_sav.bill_without_solar_bs),
            cre_bill_with_solar_bs: round2(cre_sav.bill_with_solar_bs),
            monthly_savings_bs: round2(cre_sav.monthly_savings_bs),
            monthly_savings_usd: round2(monthly_savings_usd),
            annual_savings_usd: round2(annual_savings_usd),
            financial: fin,
            roadmap,
            warnings,
        });
    }

    let summary = DailyCollectionSummary {
        months_count: monthly_kwh_series.len(),
        monthly_kwh_series: monthly_kwh_series.into_iter().map(round1).collect(),
        avg_monthly_kwh: round1(avg_monthly_kwh),
        daily_consumption_kwh: round2(daily_consumption_kwh),
        required_daily_collection_kwh: round2(required_daily_collection_kwh),
        required_kwp_reference: round2(required_kwp_ref),
        hsp_design: resource.design_hsp,
        hsp_annual_avg: round2(resource.annual_average()),
        hsp_by_month: resource.hsp_by_month,
    };

    let quote_id = Uuid::new_v4();
    let short = &quote_id.to_string()[..8].to_uppercase();
    let quote_code = format!("RENIU-{short}");

    let exchange_json = json!({
        "usd_bob": usd_bob,
        "bcb_live": bcb.live,
        "bcb_date": bcb.date,
        "custom_override": req.custom_usd_bob.is_some(),
    });
    let summary_json = serde_json::to_value(&summary).unwrap_or(Value::Null);
    let mut comparisons_json = serde_json::to_value(&comparisons).unwrap_or(Value::Array(vec![]));

    save_quote_to_history(
        pool.as_ref(),
        &ctx,
        quote_id,
        &quote_code,
        &req,
        usd_bob,
        &summary_json,
        &comparisons_json,
    )
    .await;

    if !ctx.can_view_internal {
        redact_internal_costs(&mut comparisons_json);
    }

    Ok(Json(json!({
        "success": true,
        "quote_id": quote_id,
        "quote_code": quote_code,
        "can_view_internal": ctx.can_view_internal,
        "exchange_rate": exchange_json,
        "summary": summary_json,
        "comparisons": comparisons_json,
    })))
}

// ─── Historial de cotizaciones hechas ─────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteHistoryEntry {
    pub id: String,
    pub quote_code: String,
    pub client_name: String,
    pub project_name: String,
    pub department: String,
    pub municipality: String,
    pub system_type: String,
    pub usd_bob: f64,
    pub summary: Value,
    pub comparisons: Value,
    pub created_by_name: String,
    pub created_at: String,
}

fn history_file_path() -> PathBuf {
    let base = std::env::var("STORAGE_PATH").unwrap_or_else(|_| "./storage".to_string());
    PathBuf::from(base).join("quote_history.json")
}

fn redact_internal_costs(comparisons_json: &mut Value) {
    if let Value::Array(arr) = comparisons_json {
        for item in arr {
            if let Value::Object(map) = item {
                map.remove("product_cost_usd");
                map.remove("product_cost_bs");
                map.remove("profit_usd");
                map.remove("margin_pct");
                map.remove("markup_pct");
            }
        }
    }
}

async fn save_quote_to_history(
    pool: Option<&DbPool>,
    ctx: &AccessContext,
    id: Uuid,
    quote_code: &str,
    req: &AdminQuoteRequest,
    usd_bob: f64,
    summary_json: &Value,
    comparisons_json: &Value,
) {
    if let Some(pool) = pool {
        let rate_dec = Decimal::from_f64(usd_bob).unwrap_or(Decimal::new(696, 2));
        let res = sqlx::query(
            "INSERT INTO quote_history (
                id, quote_code, client_name, project_name, department, municipality,
                system_type, usd_bob, summary_json, comparisons_json, created_by, created_by_name
            ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)",
        )
        .bind(id)
        .bind(quote_code)
        .bind(&req.site.client_name)
        .bind(&req.site.project_name)
        .bind(&req.site.department)
        .bind(&req.site.municipality)
        .bind(&req.system_type)
        .bind(rate_dec)
        .bind(summary_json)
        .bind(comparisons_json)
        .bind(ctx.user_id)
        .bind(&ctx.display_name)
        .execute(pool)
        .await;
        if let Err(e) = res {
            tracing::error!("Error guardando quote_history en PostgreSQL: {e}");
        }
        return;
    }

    // Modo local sin PostgreSQL
    let path = history_file_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut list: Vec<QuoteHistoryEntry> = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let now_str = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| "now".into());

    list.insert(
        0,
        QuoteHistoryEntry {
            id: id.to_string(),
            quote_code: quote_code.to_string(),
            client_name: req.site.client_name.clone(),
            project_name: req.site.project_name.clone(),
            department: req.site.department.clone(),
            municipality: req.site.municipality.clone(),
            system_type: req.system_type.clone(),
            usd_bob,
            summary: summary_json.clone(),
            comparisons: comparisons_json.clone(),
            created_by_name: ctx.display_name.clone(),
            created_at: now_str,
        },
    );
    list.truncate(200);
    if let Ok(json_str) = serde_json::to_string_pretty(&list) {
        let _ = std::fs::write(path, json_str);
    }
}

pub async fn list_quote_history_handler(
    Extension(pool): Extension<Option<DbPool>>,
    jar: CookieJar,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let ctx = resolve_access(pool.as_ref(), &jar)
        .await
        .map_err(|_| unauthorized_json())?;
    if !ctx.can_quote {
        return Err(forbidden_json("Sin permiso para ver historial de cotizaciones"));
    }

    let mut entries = if let Some(pool) = pool {
        let rows = sqlx::query(
            "SELECT id::text, quote_code, client_name, project_name, department, municipality,
                    system_type, usd_bob::float8 AS usd_bob, summary_json, comparisons_json,
                    created_by_name, created_at::text AS created_at
             FROM quote_history ORDER BY created_at DESC LIMIT 100",
        )
        .fetch_all(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?;

        rows.into_iter()
            .map(|r| QuoteHistoryEntry {
                id: r.try_get("id").unwrap_or_default(),
                quote_code: r.try_get("quote_code").unwrap_or_default(),
                client_name: r.try_get("client_name").unwrap_or_default(),
                project_name: r.try_get("project_name").unwrap_or_default(),
                department: r.try_get("department").unwrap_or_default(),
                municipality: r.try_get("municipality").unwrap_or_default(),
                system_type: r.try_get("system_type").unwrap_or_default(),
                usd_bob: r.try_get("usd_bob").unwrap_or(6.96),
                summary: r.try_get("summary_json").unwrap_or(Value::Null),
                comparisons: r.try_get("comparisons_json").unwrap_or(Value::Array(vec![])),
                created_by_name: r.try_get("created_by_name").unwrap_or_default(),
                created_at: r.try_get("created_at").unwrap_or_default(),
            })
            .collect()
    } else {
        std::fs::read_to_string(history_file_path())
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<QuoteHistoryEntry>>(&s).ok())
            .unwrap_or_default()
    };

    if !ctx.can_view_internal {
        for e in &mut entries {
            redact_internal_costs(&mut e.comparisons);
        }
    }

    Ok(Json(json!({
        "success": true,
        "can_view_internal": ctx.can_view_internal,
        "data": entries
    })))
}

pub async fn get_quote_history_item_handler(
    Extension(pool): Extension<Option<DbPool>>,
    jar: CookieJar,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let ctx = resolve_access(pool.as_ref(), &jar)
        .await
        .map_err(|_| unauthorized_json())?;
    if !ctx.can_quote {
        return Err(forbidden_json("Sin permiso"));
    }

    let mut found = if let Some(pool) = pool {
        let uid = Uuid::parse_str(&id).map_err(|_| {
            (StatusCode::BAD_REQUEST, Json(json!({"error": "ID inválido"})))
        })?;
        let r = sqlx::query(
            "SELECT id::text, quote_code, client_name, project_name, department, municipality,
                    system_type, usd_bob::float8 AS usd_bob, summary_json, comparisons_json,
                    created_by_name, created_at::text AS created_at
             FROM quote_history WHERE id = $1",
        )
        .bind(uid)
        .fetch_optional(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e.to_string()}))))?
        .ok_or((StatusCode::NOT_FOUND, Json(json!({"error": "Cotización no encontrada"}))))?;

        QuoteHistoryEntry {
            id: r.try_get("id").unwrap_or_default(),
            quote_code: r.try_get("quote_code").unwrap_or_default(),
            client_name: r.try_get("client_name").unwrap_or_default(),
            project_name: r.try_get("project_name").unwrap_or_default(),
            department: r.try_get("department").unwrap_or_default(),
            municipality: r.try_get("municipality").unwrap_or_default(),
            system_type: r.try_get("system_type").unwrap_or_default(),
            usd_bob: r.try_get("usd_bob").unwrap_or(6.96),
            summary: r.try_get("summary_json").unwrap_or(Value::Null),
            comparisons: r.try_get("comparisons_json").unwrap_or(Value::Array(vec![])),
            created_by_name: r.try_get("created_by_name").unwrap_or_default(),
            created_at: r.try_get("created_at").unwrap_or_default(),
        }
    } else {
        std::fs::read_to_string(history_file_path())
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<QuoteHistoryEntry>>(&s).ok())
            .unwrap_or_default()
            .into_iter()
            .find(|x| x.id == id)
            .ok_or((StatusCode::NOT_FOUND, Json(json!({"error": "Cotización no encontrada"}))))?
    };

    if !ctx.can_view_internal {
        redact_internal_costs(&mut found.comparisons);
    }

    Ok(Json(json!({ "success": true, "data": found })))
}

pub async fn session_context_handler(
    Extension(pool): Extension<Option<DbPool>>,
    jar: CookieJar,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let ctx = resolve_access(pool.as_ref(), &jar)
        .await
        .map_err(|_| unauthorized_json())?;
    Ok(Json(json!({ "success": true, "data": ctx })))
}

// ─── Exchange rate API handlers ───────────────────────────────────────────────

pub async fn get_exchange_rate_handler() -> Json<Value> {
    let r = crate::exchange_rate::current();
    Json(json!({
        "success": true,
        "data": {
            "usd_bob": r.usd_bob,
            "date": r.date,
            "live": r.live,
            "note": r.note(),
        }
    }))
}

pub async fn refresh_exchange_rate_handler() -> Json<Value> {
    match crate::exchange_rate::refresh().await {
        Ok(r) => Json(json!({
            "success": true,
            "data": {
                "usd_bob": r.usd_bob,
                "date": r.date,
                "live": r.live,
                "note": r.note(),
            }
        })),
        Err(err) => {
            let r = crate::exchange_rate::current();
            Json(json!({
                "success": false,
                "error": err,
                "data": {
                    "usd_bob": r.usd_bob,
                    "date": r.date,
                    "live": r.live,
                    "note": r.note(),
                }
            }))
        }
    }
}

// ─── HTML Page for /admin/cotizador & /admin/inventario ───────────────────────

pub async fn page_handler_admin(
    Extension(pool): Extension<Option<DbPool>>,
    jar: CookieJar,
) -> Response {
    let Ok(ctx) = resolve_access(pool.as_ref(), &jar).await else {
        return redirect_login();
    };
    if !ctx.is_admin {
        return redirect_cotizador();
    }
    render_cotizador_page(&ctx)
}

pub async fn page_handler_sales(
    Extension(pool): Extension<Option<DbPool>>,
    jar: CookieJar,
) -> Response {
    let Ok(ctx) = resolve_access(pool.as_ref(), &jar).await else {
        return redirect_login();
    };
    if !ctx.can_quote {
        return (StatusCode::FORBIDDEN, "Sin permiso para cotizador").into_response();
    }
    render_cotizador_page(&ctx)
}

fn render_cotizador_page(ctx: &AccessContext) -> Response {
    let rate = crate::exchange_rate::current();
    let html = ADMIN_COTIZADOR_HTML
        .replace("{{BCB_RATE}}", &format!("{:.2}", rate.usd_bob))
        .replace("{{BCB_NOTE}}", &rate.note())
        .replace("{{USER_LABEL}}", &format!("{} ({})", ctx.display_name, ctx.role));

    Html(html).into_response()
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

const ADMIN_COTIZADOR_HTML: &str = include_str!("admin_cotizador.html");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_santa_cruz_municipalities_hsp() {
        let scz = solar_resource_for("Santa Cruz", "Santa Cruz de la Sierra");
        let montero = solar_resource_for("Santa Cruz", "Montero");
        let camiri = solar_resource_for("Santa Cruz", "Camiri");
        assert!(scz.design_hsp > 4.0);
        assert!(montero.design_hsp < scz.design_hsp);
        assert!(camiri.annual_average() > montero.annual_average());
    }
}
