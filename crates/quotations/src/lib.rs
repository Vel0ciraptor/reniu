// RENIU Solar Platform — Quotations crate
// Cotizaciones inmutables con snapshots, versionado y separación costos internos vs públicos

use reniu_core::{ReniuError, Result};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Quotation {
    pub id: Uuid,
    pub project_id: Uuid,
    pub quote_number: String,
    pub version: i32,
    pub status: String,
    pub items_snapshot: Value,
    pub discounts_snapshot: Value,
    pub subtotal_usd: Decimal,
    pub discount_total_usd: Decimal,
    pub total_usd: Decimal,
    pub valid_until: Option<Date>,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub approved_by: Option<Uuid>,
    pub approved_at: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct QuotationItem {
    pub id: Uuid,
    pub quotation_id: Uuid,
    pub product_id: Option<Uuid>,
    pub sku: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub unit: String,
    pub quantity: Decimal,
    pub unit_price_usd: Decimal,
    pub discount_pct: Decimal,
    pub subtotal_usd: Decimal,
    /// Costo interno de adquisición — NUNCA exponer a vendedores ni clientes
    pub cost_price_usd: Option<Decimal>,
    pub sort_order: i32,
}

/// Vista comercial de partida (sin cost_price_usd)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotationItemCommercial {
    pub id: Uuid,
    pub sku: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub unit: String,
    pub quantity: Decimal,
    pub unit_price_usd: Decimal,
    pub discount_pct: Decimal,
    pub subtotal_usd: Decimal,
}

impl From<QuotationItem> for QuotationItemCommercial {
    fn from(i: QuotationItem) -> Self {
        Self {
            id: i.id,
            sku: i.sku,
            name: i.name,
            description: i.description,
            unit: i.unit,
            quantity: i.quantity,
            unit_price_usd: i.unit_price_usd,
            discount_pct: i.discount_pct,
            subtotal_usd: i.subtotal_usd,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewQuotationItem {
    pub product_id: Option<Uuid>,
    pub sku: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub unit: String,
    pub quantity: Decimal,
    pub unit_price_usd: Decimal,
    pub cost_price_usd: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateQuotationInput {
    pub project_id: Uuid,
    pub items: Vec<NewQuotationItem>,
    pub discounts_snapshot: Value,
    pub discount_total_usd: Decimal,
    pub valid_until: Option<Date>,
    pub notes: Option<String>,
}

/// Crear una nueva cotización con snapshot histórico inmutable (§9.7, §27)
pub async fn create_quotation(
    pool: &PgPool,
    input: &CreateQuotationInput,
    created_by: Uuid,
) -> Result<Quotation> {
    if input.items.is_empty() {
        return Err(ReniuError::Validation {
            message: "La cotización debe incluir al menos un ítem".into(),
        });
    }

    let mut subtotal = Decimal::ZERO;
    for item in &input.items {
        if item.quantity <= Decimal::ZERO || item.unit_price_usd < Decimal::ZERO {
            return Err(ReniuError::Validation {
                message: format!("Cantidad o precio inválido en ítem '{}'", item.name),
            });
        }
        subtotal += (item.quantity * item.unit_price_usd).round_dp(4);
    }

    let discount = input.discount_total_usd.max(Decimal::ZERO).min(subtotal);
    let total = (subtotal - discount).round_dp(4);

    let next_version: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version), 0) + 1 FROM quotations WHERE project_id = $1"
    )
    .bind(input.project_id)
    .fetch_one(pool)
    .await?;

    let quote_id = Uuid::new_v4();
    let short_id = &quote_id.to_string()[..8].to_uppercase();
    let quote_number = format!("RENIU-{short_id}-V{next_version}");
    let items_snapshot = serde_json::to_value(&input.items).unwrap_or(Value::Array(vec![]));

    let mut tx = pool.begin().await?;

    let quotation = sqlx::query_as::<_, Quotation>(
        "INSERT INTO quotations (
            id, project_id, quote_number, version, status, items_snapshot,
            discounts_snapshot, subtotal_usd, discount_total_usd, total_usd,
            valid_until, notes, created_by
        ) VALUES ($1,$2,$3,$4,'draft',$5,$6,$7,$8,$9,$10,$11,$12)
        RETURNING *"
    )
    .bind(quote_id)
    .bind(input.project_id)
    .bind(&quote_number)
    .bind(next_version)
    .bind(&items_snapshot)
    .bind(&input.discounts_snapshot)
    .bind(subtotal)
    .bind(discount)
    .bind(total)
    .bind(input.valid_until)
    .bind(&input.notes)
    .bind(created_by)
    .fetch_one(&mut *tx)
    .await?;

    for (idx, item) in input.items.iter().enumerate() {
        let line_sub = (item.quantity * item.unit_price_usd).round_dp(4);
        sqlx::query(
            "INSERT INTO quotation_items (
                id, quotation_id, product_id, sku, name, description, unit,
                quantity, unit_price_usd, discount_pct, subtotal_usd, cost_price_usd, sort_order
            ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,0,$10,$11,$12)"
        )
        .bind(Uuid::new_v4())
        .bind(quotation.id)
        .bind(item.product_id)
        .bind(&item.sku)
        .bind(&item.name)
        .bind(&item.description)
        .bind(&item.unit)
        .bind(item.quantity)
        .bind(item.unit_price_usd)
        .bind(line_sub)
        .bind(item.cost_price_usd)
        .bind(idx as i32)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(quotation)
}

pub async fn approve_quotation(pool: &PgPool, id: Uuid, approver_id: Uuid) -> Result<Quotation> {
    sqlx::query_as::<_, Quotation>(
        "UPDATE quotations SET
            status = 'approved',
            approved_by = $2,
            approved_at = NOW(),
            updated_at = NOW()
         WHERE id = $1 AND status IN ('draft','pending_review')
         RETURNING *"
    )
    .bind(id)
    .bind(approver_id)
    .fetch_optional(pool)
    .await?
    .ok_or(ReniuError::NotFound {
        resource: format!("quotation/{id}"),
    })
}
