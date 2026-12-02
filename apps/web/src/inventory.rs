// RENIU Solar Platform — Inventario local / híbrido (precio producto + costo final + marcas)
// Funciona sin PostgreSQL guardando en ./storage/inventory.json y se integra con el cotizador.

use axum::{
    extract::{Extension, Path},
    http::StatusCode,
    response::Json,
};
use axum_extra::extract::CookieJar;
use reniu_database::DbPool;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use uuid::Uuid;

use crate::access::{forbidden_json, resolve_access, unauthorized_json};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryItem {
    pub id: String,
    /// panel | inverter | battery | mppt | structure | other
    pub category: String,
    pub brand: String,
    pub model: String,
    #[serde(default)]
    pub sku: String,
    #[serde(default = "default_unit")]
    pub unit: String,
    /// Moneda base ingresada: "USD" | "BOB"
    #[serde(default = "default_currency")]
    pub currency: String,
    /// Precio de producto (costo de adquisición / proveedor) — interno admin/equipo
    pub product_price: f64,
    /// Costo final al cliente (precio de venta final)
    pub final_cost: f64,
    // Especificaciones de panel
    pub power_wp: Option<f64>,
    pub width_m: Option<f64>,
    pub height_m: Option<f64>,
    pub efficiency_pct: Option<f64>,
    pub voc_v: Option<f64>,
    pub vmp_v: Option<f64>,
    pub isc_a: Option<f64>,
    pub imp_a: Option<f64>,
    // Especificaciones de inversor
    pub rated_kw: Option<f64>,
    pub max_dc_kw: Option<f64>,
    pub mppt_min_v: Option<f64>,
    pub mppt_max_v: Option<f64>,
    pub max_input_v: Option<f64>,
    pub max_input_a: Option<f64>,
    // Especificaciones de batería
    pub capacity_kwh: Option<f64>,
    pub voltage_v: Option<f64>,
    pub dod_pct: Option<f64>,
    pub round_trip_eff_pct: Option<f64>,
    // Otros
    pub warranty_years: Option<u32>,
    pub notes: Option<String>,
}

fn default_unit() -> String {
    "ud".to_string()
}

fn default_currency() -> String {
    "USD".to_string()
}

impl InventoryItem {
    /// Precio de producto convertido a USD según el tipo de cambio vigente
    pub fn product_price_usd(&self, usd_bob: f64) -> f64 {
        if self.currency.eq_ignore_ascii_case("BOB") {
            self.product_price / usd_bob.max(0.01)
        } else {
            self.product_price
        }
    }

    /// Costo final al cliente convertido a USD según el tipo de cambio vigente
    pub fn final_cost_usd(&self, usd_bob: f64) -> f64 {
        if self.currency.eq_ignore_ascii_case("BOB") {
            self.final_cost / usd_bob.max(0.01)
        } else {
            self.final_cost
        }
    }

    pub fn area_m2(&self) -> f64 {
        match (self.width_m, self.height_m) {
            (Some(w), Some(h)) if w > 0.0 && h > 0.0 => w * h,
            _ => 2.58, // 1.134 × 2.278 estándar solo si no se cargó dimensión
        }
    }
}

fn inventory_path() -> PathBuf {
    let base = std::env::var("STORAGE_PATH").unwrap_or_else(|_| "./storage".to_string());
    PathBuf::from(base).join("inventory.json")
}

pub fn load_inventory() -> Vec<InventoryItem> {
    let path = inventory_path();
    match std::fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

pub fn save_inventory(items: &[InventoryItem]) -> Result<(), String> {
    let path = inventory_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Error creando directorio: {e}"))?;
    }
    let json = serde_json::to_string_pretty(items).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| format!("Error guardando inventario: {e}"))
}

#[derive(Debug, Deserialize)]
pub struct UpsertInventoryPayload {
    pub id: Option<String>,
    pub category: String,
    pub brand: String,
    pub model: String,
    pub sku: Option<String>,
    pub unit: Option<String>,
    pub currency: Option<String>,
    pub product_price: f64,
    pub final_cost: f64,
    pub power_wp: Option<f64>,
    pub width_m: Option<f64>,
    pub height_m: Option<f64>,
    pub efficiency_pct: Option<f64>,
    pub voc_v: Option<f64>,
    pub vmp_v: Option<f64>,
    pub isc_a: Option<f64>,
    pub imp_a: Option<f64>,
    pub rated_kw: Option<f64>,
    pub max_dc_kw: Option<f64>,
    pub mppt_min_v: Option<f64>,
    pub mppt_max_v: Option<f64>,
    pub max_input_v: Option<f64>,
    pub max_input_a: Option<f64>,
    pub capacity_kwh: Option<f64>,
    pub voltage_v: Option<f64>,
    pub dod_pct: Option<f64>,
    pub round_trip_eff_pct: Option<f64>,
    pub warranty_years: Option<u32>,
    pub notes: Option<String>,
}

pub async fn list_handler(
    Extension(pool): Extension<Option<DbPool>>,
    jar: CookieJar,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let ctx = resolve_access(pool.as_ref(), &jar)
        .await
        .map_err(|_| unauthorized_json())?;
    let rate = crate::exchange_rate::current();
    let items = load_inventory();
    let enriched: Vec<Value> = items
        .into_iter()
        .map(|mut item| {
            let cost_usd = item.product_price_usd(rate.usd_bob);
            let final_usd = item.final_cost_usd(rate.usd_bob);
            let profit_usd = final_usd - cost_usd;
            let margin_pct = if final_usd > 0.0 {
                (profit_usd / final_usd) * 100.0
            } else {
                0.0
            };
            let markup_pct = if cost_usd > 0.0 {
                (profit_usd / cost_usd) * 100.0
            } else {
                0.0
            };

            if !ctx.can_view_internal {
                // Vendedor / Marcos no visualiza precios de adquisición ni márgenes internos
                item.product_price = 0.0;
                return json!({
                    "item": item,
                    "computed": {
                        "final_cost_usd": (final_usd * 100.0).round() / 100.0,
                        "final_cost_bs": (final_usd * rate.usd_bob * 100.0).round() / 100.0,
                    }
                });
            }

            json!({
                "item": item,
                "computed": {
                    "product_price_usd": (cost_usd * 100.0).round() / 100.0,
                    "product_price_bs": (cost_usd * rate.usd_bob * 100.0).round() / 100.0,
                    "final_cost_usd": (final_usd * 100.0).round() / 100.0,
                    "final_cost_bs": (final_usd * rate.usd_bob * 100.0).round() / 100.0,
                    "profit_usd": (profit_usd * 100.0).round() / 100.0,
                    "margin_pct": (margin_pct * 100.0).round() / 100.0,
                    "markup_pct": (markup_pct * 100.0).round() / 100.0,
                }
            })
        })
        .collect();

    Ok(Json(json!({
        "success": true,
        "usd_bob": rate.usd_bob,
        "can_view_internal": ctx.can_view_internal,
        "data": enriched
    })))
}

pub async fn upsert_handler(
    Extension(pool): Extension<Option<DbPool>>,
    jar: CookieJar,
    Json(payload): Json<UpsertInventoryPayload>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let ctx = resolve_access(pool.as_ref(), &jar)
        .await
        .map_err(|_| unauthorized_json())?;
    if !ctx.can_edit_inventory {
        return Err(forbidden_json("Solo administradores pueden modificar el inventario"));
    }
    if payload.brand.trim().is_empty() || payload.model.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Marca y modelo son obligatorios"})),
        ));
    }
    if payload.product_price < 0.0 || payload.final_cost < 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "El precio de producto y costo final no pueden ser negativos"})),
        ));
    }

    let mut items = load_inventory();
    let id = payload
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let new_item = InventoryItem {
        id: id.clone(),
        category: payload.category,
        brand: payload.brand.trim().to_string(),
        model: payload.model.trim().to_string(),
        sku: payload.sku.unwrap_or_default().trim().to_string(),
        unit: payload.unit.unwrap_or_else(default_unit),
        currency: payload.currency.unwrap_or_else(default_currency),
        product_price: payload.product_price,
        final_cost: payload.final_cost,
        power_wp: payload.power_wp,
        width_m: payload.width_m,
        height_m: payload.height_m,
        efficiency_pct: payload.efficiency_pct,
        voc_v: payload.voc_v,
        vmp_v: payload.vmp_v,
        isc_a: payload.isc_a,
        imp_a: payload.imp_a,
        rated_kw: payload.rated_kw,
        max_dc_kw: payload.max_dc_kw,
        mppt_min_v: payload.mppt_min_v,
        mppt_max_v: payload.mppt_max_v,
        max_input_v: payload.max_input_v,
        max_input_a: payload.max_input_a,
        capacity_kwh: payload.capacity_kwh,
        voltage_v: payload.voltage_v,
        dod_pct: payload.dod_pct,
        round_trip_eff_pct: payload.round_trip_eff_pct,
        warranty_years: payload.warranty_years,
        notes: payload.notes,
    };

    if let Some(pos) = items.iter().position(|x| x.id == id) {
        items[pos] = new_item.clone();
    } else {
        items.push(new_item.clone());
    }

    save_inventory(&items)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))))?;

    Ok(Json(json!({ "success": true, "data": new_item })))
}

pub async fn delete_handler(
    Extension(pool): Extension<Option<DbPool>>,
    jar: CookieJar,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let ctx = resolve_access(pool.as_ref(), &jar)
        .await
        .map_err(|_| unauthorized_json())?;
    if !ctx.can_edit_inventory {
        return Err(forbidden_json("Solo administradores pueden eliminar productos"));
    }
    let mut items = load_inventory();
    let before = items.len();
    items.retain(|x| x.id != id);
    if items.len() == before {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({"error": "Producto no encontrado en inventario"})),
        ));
    }
    save_inventory(&items)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))))?;
    Ok(Json(json!({ "success": true })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_bob_and_usd_inventory_prices() {
        let item = InventoryItem {
            id: "1".into(),
            category: "panel".into(),
            brand: "Marca Test".into(),
            model: "550W".into(),
            sku: "SKU-1".into(),
            unit: "ud".into(),
            currency: "BOB".into(),
            product_price: 1000.0,
            final_cost: 1400.0,
            power_wp: Some(550.0),
            width_m: Some(1.134),
            height_m: Some(2.278),
            efficiency_pct: Some(21.3),
            voc_v: Some(49.8),
            vmp_v: Some(41.9),
            isc_a: Some(13.9),
            imp_a: Some(13.1),
            rated_kw: None,
            max_dc_kw: None,
            mppt_min_v: None,
            mppt_max_v: None,
            max_input_v: None,
            max_input_a: None,
            capacity_kwh: None,
            voltage_v: None,
            dod_pct: None,
            round_trip_eff_pct: None,
            warranty_years: Some(25),
            notes: None,
        };
        assert!((item.product_price_usd(10.0) - 100.0).abs() < 1e-6);
        assert!((item.final_cost_usd(10.0) - 140.0).abs() < 1e-6);
        assert!((item.area_m2() - 2.583252).abs() < 1e-4);
    }
}
