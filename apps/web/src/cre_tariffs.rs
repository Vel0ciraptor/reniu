// RENIU Solar Platform — Modelo tarifario adaptable de la red CRE (Santa Cruz, Bolivia)
// Soporta bloques/tramos escalonados (Bs/kWh), cargo fijo, cargo por demanda (Bs/kW),
// tasas no desplazables y compensación/crédito de excedentes inyectados a la red.

use axum::{extract::{Extension, Path}, http::StatusCode, response::Json};
use axum_extra::extract::CookieJar;
use reniu_database::DbPool;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use uuid::Uuid;

use crate::access::{forbidden_json, resolve_access, unauthorized_json};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreTier {
    /// Límite superior del bloque en kWh/mes (None = infinito para el último tramo)
    pub up_to_kwh: Option<f64>,
    /// Tarifa en Bs/kWh para este bloque
    pub rate_bs_kwh: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreTariffProfile {
    pub id: String,
    pub name: String,
    /// domiciliaria | general | industrial | personalizada
    pub category: String,
    /// Cargo fijo mensual CRE (Bs)
    pub fixed_charge_bs: f64,
    /// Cargo por demanda máxima (Bs/kW-mes) para comercial/industrial
    pub demand_charge_bs_kw: f64,
    /// Porcentaje adicional de tasas municipales/aseo/alumbrado que no se desplazan con solar (%)
    pub non_displaceable_pct: f64,
    /// Porcentaje de energía solar autoconsumida directamente durante el día (%)
    pub self_consumption_pct: f64,
    /// Crédito/tarifa reconocida por kWh exportado a la red CRE (Bs/kWh)
    pub export_credit_bs_kwh: f64,
    /// Tramos de consumo en orden ascendente
    pub tiers: Vec<CreTier>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreBillBreakdown {
    pub kwh: f64,
    pub energy_charge_bs: f64,
    pub fixed_charge_bs: f64,
    pub demand_charge_bs: f64,
    pub non_displaceable_bs: f64,
    pub total_bill_bs: f64,
    pub avg_energy_rate_bs_kwh: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreSavingsResult {
    pub bill_without_solar_bs: f64,
    pub bill_with_solar_bs: f64,
    pub self_consumed_kwh: f64,
    pub exported_kwh: f64,
    pub grid_imported_kwh: f64,
    pub export_credit_bs: f64,
    pub monthly_savings_bs: f64,
}

/// Perfiles referenciales iniciales adaptables para CRE Santa Cruz (editables por el usuario)
pub fn default_cre_profiles() -> Vec<CreTariffProfile> {
    vec![
        CreTariffProfile {
            id: "cre-domiciliaria".into(),
            name: "CRE Santa Cruz — Domiciliaria (Editable)".into(),
            category: "domiciliaria".into(),
            fixed_charge_bs: 15.0,
            demand_charge_bs_kw: 0.0,
            non_displaceable_pct: 12.0,
            self_consumption_pct: 65.0,
            export_credit_bs_kwh: 0.45,
            tiers: vec![
                CreTier { up_to_kwh: Some(120.0), rate_bs_kwh: 0.68 },
                CreTier { up_to_kwh: Some(300.0), rate_bs_kwh: 0.82 },
                CreTier { up_to_kwh: Some(600.0), rate_bs_kwh: 0.98 },
                CreTier { up_to_kwh: None, rate_bs_kwh: 1.15 },
            ],
        },
        CreTariffProfile {
            id: "cre-general".into(),
            name: "CRE Santa Cruz — General / Comercial (Editable)".into(),
            category: "general".into(),
            fixed_charge_bs: 35.0,
            demand_charge_bs_kw: 45.0,
            non_displaceable_pct: 10.0,
            self_consumption_pct: 80.0,
            export_credit_bs_kwh: 0.55,
            tiers: vec![
                CreTier { up_to_kwh: Some(500.0), rate_bs_kwh: 1.05 },
                CreTier { up_to_kwh: Some(1500.0), rate_bs_kwh: 1.18 },
                CreTier { up_to_kwh: None, rate_bs_kwh: 1.28 },
            ],
        },
        CreTariffProfile {
            id: "cre-industrial".into(),
            name: "CRE Santa Cruz — Industrial BT/MT (Editable)".into(),
            category: "industrial".into(),
            fixed_charge_bs: 90.0,
            demand_charge_bs_kw: 68.0,
            non_displaceable_pct: 5.0,
            self_consumption_pct: 90.0,
            export_credit_bs_kwh: 0.50,
            tiers: vec![
                CreTier { up_to_kwh: Some(2000.0), rate_bs_kwh: 0.92 },
                CreTier { up_to_kwh: None, rate_bs_kwh: 1.04 },
            ],
        },
    ]
}

fn tariffs_path() -> PathBuf {
    let base = std::env::var("STORAGE_PATH").unwrap_or_else(|_| "./storage".to_string());
    PathBuf::from(base).join("cre_tariffs.json")
}

pub fn load_profiles() -> Vec<CreTariffProfile> {
    let path = tariffs_path();
    match std::fs::read_to_string(&path) {
        Ok(raw) => {
            let parsed: Vec<CreTariffProfile> = serde_json::from_str(&raw).unwrap_or_default();
            if parsed.is_empty() {
                default_cre_profiles()
            } else {
                parsed
            }
        }
        Err(_) => default_cre_profiles(),
    }
}

pub fn save_profiles(profiles: &[CreTariffProfile]) -> Result<(), String> {
    let path = tariffs_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Error creando directorio: {e}"))?;
    }
    let json = serde_json::to_string_pretty(profiles).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| format!("Error guardando tarifas CRE: {e}"))
}

/// Calcular factura CRE desglosada para un consumo mensual dado (kWh) y demanda máxima (kW)
pub fn compute_cre_bill_bs(
    kwh: f64,
    peak_kw: f64,
    profile: &CreTariffProfile,
) -> CreBillBreakdown {
    let kwh = kwh.max(0.0);
    let mut remaining = kwh;
    let mut prev_cap = 0.0;
    let mut energy_charge = 0.0;

    for tier in &profile.tiers {
        if remaining <= 0.0 {
            break;
        }
        let block_kwh = match tier.up_to_kwh {
            Some(limit) => {
                let width = (limit - prev_cap).max(0.0);
                prev_cap = limit;
                remaining.min(width)
            }
            None => remaining,
        };
        energy_charge += block_kwh * tier.rate_bs_kwh.max(0.0);
        remaining -= block_kwh;
    }

    if remaining > 0.0 {
        let fallback_rate = profile.tiers.last().map(|t| t.rate_bs_kwh).unwrap_or(0.85);
        energy_charge += remaining * fallback_rate;
    }

    let demand_charge = peak_kw.max(0.0) * profile.demand_charge_bs_kw.max(0.0);
    let subtotal_electric = energy_charge + profile.fixed_charge_bs.max(0.0) + demand_charge;
    let non_displaceable = subtotal_electric * (profile.non_displaceable_pct.clamp(0.0, 60.0) / 100.0);
    let total = subtotal_electric + non_displaceable;
    let avg_rate = if kwh > 0.0 { energy_charge / kwh } else { 0.0 };

    CreBillBreakdown {
        kwh,
        energy_charge_bs: energy_charge,
        fixed_charge_bs: profile.fixed_charge_bs.max(0.0),
        demand_charge_bs: demand_charge,
        non_displaceable_bs: non_displaceable,
        total_bill_bs: total,
        avg_energy_rate_bs_kwh: avg_rate,
    }
}

/// Estimar kWh mensuales a partir de una factura total CRE en Bs mediante bisección
pub fn estimate_kwh_from_bill_bs(
    bill_bs: f64,
    peak_kw: f64,
    profile: &CreTariffProfile,
) -> f64 {
    let base_bill = compute_cre_bill_bs(0.0, peak_kw, profile).total_bill_bs;
    if bill_bs <= base_bill {
        return 0.0;
    }
    let mut lo = 0.0;
    let mut hi = 200_000.0;
    for _ in 0..50 {
        let mid = (lo + hi) * 0.5;
        let calc = compute_cre_bill_bs(mid, peak_kw, profile).total_bill_bs;
        if calc < bill_bs {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) * 0.5
}

/// Calcular ahorro mensual real considerando bloques CRE, autoconsumo y crédito por excedentes
pub fn compute_monthly_cre_savings(
    consumed_kwh: f64,
    generated_kwh: f64,
    peak_kw: f64,
    profile: &CreTariffProfile,
) -> CreSavingsResult {
    let base_bill = compute_cre_bill_bs(consumed_kwh, peak_kw, profile);
    let self_ratio = (profile.self_consumption_pct.clamp(0.0, 100.0)) / 100.0;

    let self_consumed = (generated_kwh * self_ratio).min(consumed_kwh).max(0.0);
    let exported = (generated_kwh - self_consumed).max(0.0);
    let grid_imported = (consumed_kwh - self_consumed).max(0.0);

    let new_bill = compute_cre_bill_bs(grid_imported, peak_kw, profile);
    let export_credit = exported * profile.export_credit_bs_kwh.max(0.0);

    // El crédito por excedentes compensa hasta el cargo energético de la factura CRE
    let net_bill_after_credit = (new_bill.total_bill_bs - export_credit).max(
        new_bill.fixed_charge_bs + new_bill.non_displaceable_bs,
    );
    let savings = (base_bill.total_bill_bs - net_bill_after_credit).max(0.0);

    CreSavingsResult {
        bill_without_solar_bs: base_bill.total_bill_bs,
        bill_with_solar_bs: net_bill_after_credit,
        self_consumed_kwh: self_consumed,
        exported_kwh: exported,
        grid_imported_kwh: grid_imported,
        export_credit_bs: export_credit,
        monthly_savings_bs: savings,
    }
}

// ─── API Handlers ─────────────────────────────────────────────────────────────

pub async fn list_profiles_handler() -> Json<Value> {
    Json(json!({
        "success": true,
        "data": load_profiles()
    }))
}

pub async fn save_profile_handler(
    Extension(pool): Extension<Option<DbPool>>,
    jar: CookieJar,
    Json(mut payload): Json<CreTariffProfile>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let ctx = resolve_access(pool.as_ref(), &jar)
        .await
        .map_err(|_| unauthorized_json())?;
    if !ctx.can_edit_cre {
        return Err(forbidden_json("Solo administradores pueden guardar perfiles CRE"));
    }
    if payload.name.trim().is_empty() || payload.tiers.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Nombre del perfil CRE y al menos un tramo son obligatorios"})),
        ));
    }
    if payload.id.trim().is_empty() {
        payload.id = format!("cre-{}", Uuid::new_v4());
    }
    let mut profiles = load_profiles();
    if let Some(pos) = profiles.iter().position(|p| p.id == payload.id) {
        profiles[pos] = payload.clone();
    } else {
        profiles.push(payload.clone());
    }
    save_profiles(&profiles)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))))?;
    Ok(Json(json!({ "success": true, "data": payload })))
}

pub async fn delete_profile_handler(
    Extension(pool): Extension<Option<DbPool>>,
    jar: CookieJar,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let ctx = resolve_access(pool.as_ref(), &jar)
        .await
        .map_err(|_| unauthorized_json())?;
    if !ctx.can_edit_cre {
        return Err(forbidden_json("Solo administradores pueden eliminar perfiles CRE"));
    }
    let mut profiles = load_profiles();
    let before = profiles.len();
    profiles.retain(|p| p.id != id);
    if profiles.len() == before {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({"error": "Perfil CRE no encontrado"})),
        ));
    }
    save_profiles(&profiles)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))))?;
    Ok(Json(json!({ "success": true })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiered_cre_bill_and_inversion_are_consistent() {
        let profile = &default_cre_profiles()[0];
        let bill = compute_cre_bill_bs(450.0, 0.0, profile);
        let recovered_kwh = estimate_kwh_from_bill_bs(bill.total_bill_bs, 0.0, profile);
        assert!((recovered_kwh - 450.0).abs() < 0.5);
    }

    #[test]
    fn cre_solar_savings_accounts_for_self_consumption_and_exports() {
        let profile = &default_cre_profiles()[0];
        let sav = compute_monthly_cre_savings(500.0, 520.0, 0.0, profile);
        assert!(sav.monthly_savings_bs > 0.0);
        assert!(sav.bill_with_solar_bs < sav.bill_without_solar_bs);
    }
}
