// RENIU Solar Platform — Discounts crate
// 8 tipos de descuento, reglas de validación, autorizaciones y snapshots

use reniu_core::{ReniuError, Result};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;
use std::collections::HashSet;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DiscountType {
    Percentage,
    Fixed,
    Category,
    Product,
    Labor,
    Project,
    Volume,
    Special,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AuthorizationLevel {
    Automatic,
    Authorized,
    Special,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Discount {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub discount_type: String,
    pub value: Decimal,
    pub currency: Option<String>,
    pub starts_at: Option<OffsetDateTime>,
    pub ends_at: Option<OffsetDateTime>,
    pub is_active: bool,
    pub applicable_categories: Option<Value>,
    pub applicable_products: Option<Value>,
    pub applicable_system_types: Option<Value>,
    pub client_type: Option<String>,
    pub minimum_amount_usd: Option<Decimal>,
    pub minimum_quantity: Option<i32>,
    pub authorization_level: String,
    pub max_discount_pct: Option<Decimal>,
    pub max_discount_usd: Option<Decimal>,
    pub priority: i32,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotationLineForDiscount {
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub is_labor: bool,
    pub quantity: Decimal,
    pub subtotal_usd: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedDiscountSnapshot {
    pub discount_id: Uuid,
    pub name: String,
    pub discount_type: String,
    pub authorization_level: String,
    pub original_amount_usd: Decimal,
    pub discounted_amount_usd: Decimal,
    pub final_amount_usd: Decimal,
    pub applied_by: Uuid,
    pub approved_by: Option<Uuid>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscountEvaluationResult {
    pub original_total_usd: Decimal,
    pub total_discount_usd: Decimal,
    pub final_total_usd: Decimal,
    pub applied: Vec<AppliedDiscountSnapshot>,
}

/// Evaluar y aplicar descuentos validando todas las reglas (§11.5 - §11.6):
/// - Sin duplicar el mismo descuento
/// - Sin promociones vencidas o inactivas
/// - Verificando nivel de autorización (automatic / authorized / special)
/// - Sin exceder límites máximos
/// - Sin generar precios finales negativos
pub fn evaluate_discounts(
    discounts: &[Discount],
    lines: &[QuotationLineForDiscount],
    system_type: &str,
    client_type: &str,
    user_id: Uuid,
    has_authorized_perm: bool,
    manager_approved_ids: &HashSet<Uuid>,
    now: OffsetDateTime,
) -> Result<DiscountEvaluationResult> {
    let original_total: Decimal = lines.iter().map(|l| l.subtotal_usd).sum();
    if original_total < Decimal::ZERO {
        return Err(ReniuError::Validation {
            message: "El subtotal original no puede ser negativo".into(),
        });
    }

    let mut seen_ids = HashSet::new();
    let mut sorted: Vec<&Discount> = discounts.iter().collect();
    sorted.sort_by_key(|d| d.priority);

    let mut remaining_total = original_total;
    let mut total_discount = Decimal::ZERO;
    let mut applied = Vec::new();
    let hundred = Decimal::new(100, 0);

    for d in sorted {
        // 1. Evitar aplicar dos veces el mismo descuento
        if !seen_ids.insert(d.id) {
            return Err(ReniuError::Validation {
                message: format!("No se puede aplicar dos veces el descuento '{}'", d.name),
            });
        }

        // 2. Vigencia y estado
        if !d.is_active {
            return Err(ReniuError::Validation {
                message: format!("El descuento '{}' no está activo", d.name),
            });
        }
        if let Some(start) = d.starts_at {
            if now < start {
                return Err(ReniuError::Validation {
                    message: format!("El descuento '{}' aún no está vigente", d.name),
                });
            }
        }
        if let Some(end) = d.ends_at {
            if now > end {
                return Err(ReniuError::Validation {
                    message: format!("El descuento '{}' está vencido", d.name),
                });
            }
        }

        // 3. Autorización
        match d.authorization_level.as_str() {
            "automatic" => {}
            "authorized" => {
                if !has_authorized_perm && !manager_approved_ids.contains(&d.id) {
                    return Err(ReniuError::Forbidden {
                        permission: "discounts.apply (requiere permiso autorizado)".into(),
                    });
                }
            }
            "special" => {
                if !manager_approved_ids.contains(&d.id) {
                    return Err(ReniuError::Forbidden {
                        permission: "discounts.approve (requiere aprobación de gerencia)".into(),
                    });
                }
            }
            other => {
                return Err(ReniuError::Validation {
                    message: format!("Nivel de autorización desconocido: {other}"),
                });
            }
        }

        // 4. Condiciones de sistema / cliente / monto mínimo
        if let Some(ref ct) = d.client_type {
            if !ct.eq_ignore_ascii_case(client_type) {
                return Err(ReniuError::Validation {
                    message: format!("El descuento '{}' no aplica al tipo de cliente '{client_type}'", d.name),
                });
            }
        }
        if let Some(Value::Array(ref sys_types)) = d.applicable_system_types {
            let ok = sys_types
                .iter()
                .any(|v| v.as_str().map(|s| s.eq_ignore_ascii_case(system_type)).unwrap_or(false));
            if !ok {
                return Err(ReniuError::Validation {
                    message: format!("El descuento '{}' no aplica a sistema '{system_type}'", d.name),
                });
            }
        }
        if let Some(min_amt) = d.minimum_amount_usd {
            if original_total < min_amt {
                return Err(ReniuError::Validation {
                    message: format!("El descuento '{}' requiere un importe mínimo de ${min_amt} USD", d.name),
                });
            }
        }

        // 5. Base elegible según tipo de descuento
        let eligible_base: Decimal = match d.discount_type.as_str() {
            "labor" => lines.iter().filter(|l| l.is_labor).map(|l| l.subtotal_usd).sum(),
            "category" => {
                let allowed_cats: HashSet<String> = d
                    .applicable_categories
                    .as_ref()
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|x| x.as_str().map(|s| s.to_lowercase()))
                            .collect()
                    })
                    .unwrap_or_default();
                lines
                    .iter()
                    .filter(|l| {
                        l.category_id
                            .map(|cid| allowed_cats.contains(&cid.to_string().to_lowercase()))
                            .unwrap_or(false)
                    })
                    .map(|l| l.subtotal_usd)
                    .sum()
            }
            "product" => {
                let allowed_prods: HashSet<String> = d
                    .applicable_products
                    .as_ref()
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|x| x.as_str().map(|s| s.to_lowercase()))
                            .collect()
                    })
                    .unwrap_or_default();
                lines
                    .iter()
                    .filter(|l| {
                        l.product_id
                            .map(|pid| allowed_prods.contains(&pid.to_string().to_lowercase()))
                            .unwrap_or(false)
                    })
                    .map(|l| l.subtotal_usd)
                    .sum()
            }
            _ => remaining_total,
        };

        if eligible_base <= Decimal::ZERO {
            return Err(ReniuError::Validation {
                message: format!("El descuento '{}' no tiene partidas elegibles en esta cotización", d.name),
            });
        }

        // 6. Calcular monto descontado
        let mut discount_amt = match d.discount_type.as_str() {
            "fixed" => d.value,
            _ => (eligible_base * d.value / hundred).round_dp(4),
        };

        // Aplicar límites máximos configurados
        if let Some(max_pct) = d.max_discount_pct {
            let cap_pct = (eligible_base * max_pct / hundred).round_dp(4);
            if discount_amt > cap_pct {
                discount_amt = cap_pct;
            }
        }
        if let Some(max_usd) = d.max_discount_usd {
            if discount_amt > max_usd {
                discount_amt = max_usd;
            }
        }

        // Nunca generar precio final negativo
        if discount_amt > remaining_total {
            discount_amt = remaining_total;
        }
        if discount_amt < Decimal::ZERO {
            discount_amt = Decimal::ZERO;
        }

        let before = remaining_total;
        remaining_total = (remaining_total - discount_amt).round_dp(4);
        total_discount = (total_discount + discount_amt).round_dp(4);

        applied.push(AppliedDiscountSnapshot {
            discount_id: d.id,
            name: d.name.clone(),
            discount_type: d.discount_type.clone(),
            authorization_level: d.authorization_level.clone(),
            original_amount_usd: before,
            discounted_amount_usd: discount_amt,
            final_amount_usd: remaining_total,
            applied_by: user_id,
            approved_by: if manager_approved_ids.contains(&d.id) {
                Some(user_id)
            } else {
                None
            },
            reason: None,
        });
    }

    Ok(DiscountEvaluationResult {
        original_total_usd: original_total.round_dp(4),
        total_discount_usd: total_discount,
        final_total_usd: remaining_total,
        applied,
    })
}

pub async fn list_active_discounts(pool: &PgPool) -> Result<Vec<Discount>> {
    let rows = sqlx::query_as::<_, Discount>(
        "SELECT * FROM discounts WHERE is_active = true ORDER BY priority ASC, name ASC"
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_discount(id: Uuid, pct: i64, auth: &str) -> Discount {
        let now = OffsetDateTime::now_utc();
        Discount {
            id,
            name: "Promo Comercial".into(),
            description: None,
            discount_type: "percentage".into(),
            value: Decimal::new(pct, 0),
            currency: Some("USD".into()),
            starts_at: None,
            ends_at: None,
            is_active: true,
            applicable_categories: None,
            applicable_products: None,
            applicable_system_types: None,
            client_type: None,
            minimum_amount_usd: None,
            minimum_quantity: None,
            authorization_level: auth.into(),
            max_discount_pct: None,
            max_discount_usd: None,
            priority: 1,
            created_by: None,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn rejects_special_discount_without_manager_approval() {
        let d = sample_discount(Uuid::new_v4(), 15, "special");
        let lines = vec![QuotationLineForDiscount {
            product_id: None,
            category_id: None,
            is_labor: false,
            quantity: Decimal::ONE,
            subtotal_usd: Decimal::new(1000, 0),
        }];
        let res = evaluate_discounts(
            &[d],
            &lines,
            "on_grid",
            "residential",
            Uuid::new_v4(),
            true,
            &HashSet::new(),
            OffsetDateTime::now_utc(),
        );
        assert!(matches!(res, Err(ReniuError::Forbidden { .. })));
    }

    #[test]
    fn prevents_negative_final_price_and_duplicate_discount() {
        let id = Uuid::new_v4();
        let mut d = sample_discount(id, 50, "automatic");
        d.discount_type = "fixed".into();
        d.value = Decimal::new(2000, 0);

        let lines = vec![QuotationLineForDiscount {
            product_id: None,
            category_id: None,
            is_labor: false,
            quantity: Decimal::ONE,
            subtotal_usd: Decimal::new(1000, 0),
        }];

        let res = evaluate_discounts(
            &[d.clone()],
            &lines,
            "on_grid",
            "residential",
            Uuid::new_v4(),
            false,
            &HashSet::new(),
            OffsetDateTime::now_utc(),
        )
        .unwrap();
        assert_eq!(res.final_total_usd, Decimal::ZERO);

        let dup = evaluate_discounts(
            &[d.clone(), d],
            &lines,
            "on_grid",
            "residential",
            Uuid::new_v4(),
            false,
            &HashSet::new(),
            OffsetDateTime::now_utc(),
        );
        assert!(dup.is_err());
    }
}
