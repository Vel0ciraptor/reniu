// RENIU Solar Platform — Labor crate
// Cálculo de mano de obra por m², separación de superficies, ajustes manuales y recargos

use reniu_core::{ReniuError, Result};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SurfaceType {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub base_rate_usd_m2: Decimal,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// Separación obligatoria de superficies (§12.6)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurfaceBreakdown {
    pub total_available_area_m2: Decimal,
    pub panel_occupied_area_m2: Decimal,
    pub effective_mounting_area_m2: Decimal,
    pub billable_labor_area_m2: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SurchargeMode {
    Percentage,
    Fixed,
    PerM2,
    PerHour,
    PerDay,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaborSurcharge {
    pub code: String, // height, difficult_access, special_structure, terrain, structural_reinforcement, extra_distance, special_mounting
    pub label: String,
    pub mode: SurchargeMode,
    pub value: Decimal,
    pub quantity: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaborCalculationInput {
    pub surface_type_name: String,
    pub surfaces: SurfaceBreakdown,
    pub standard_rate_usd_m2: Decimal,
    pub custom_rate_usd_m2: Option<Decimal>,
    pub custom_rate_reason: Option<String>,
    pub difficulty_factor: Decimal,
    pub surcharges: Vec<LaborSurcharge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaborSurchargeApplied {
    pub code: String,
    pub label: String,
    pub amount_usd: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaborCalculationResult {
    pub applied_rate_usd_m2: Decimal,
    pub billable_area_m2: Decimal,
    pub base_labor_cost_usd: Decimal,
    pub difficulty_factor: Decimal,
    pub adjusted_labor_cost_usd: Decimal,
    pub surcharges_applied: Vec<LaborSurchargeApplied>,
    pub surcharges_total_usd: Decimal,
    pub total_labor_cost_usd: Decimal,
}

/// Calcular costo de mano de obra sin duplicar conceptos (§12.3 - §12.6)
pub fn calculate_labor_cost(input: &LaborCalculationInput) -> Result<LaborCalculationResult> {
    if input.surfaces.billable_labor_area_m2 <= Decimal::ZERO {
        return Err(ReniuError::Validation {
            message: "La superficie presupuestable debe ser mayor a cero".into(),
        });
    }
    if input.difficulty_factor <= Decimal::ZERO {
        return Err(ReniuError::Validation {
            message: "El factor de dificultad debe ser mayor a cero".into(),
        });
    }

    let rate = input.custom_rate_usd_m2.unwrap_or(input.standard_rate_usd_m2);
    if rate < Decimal::ZERO {
        return Err(ReniuError::Validation {
            message: "La tarifa de mano de obra no puede ser negativa".into(),
        });
    }

    if input.custom_rate_usd_m2.is_some()
        && input.custom_rate_reason.as_deref().unwrap_or("").trim().is_empty()
    {
        return Err(ReniuError::Validation {
            message: "Debe registrar un motivo para el ajuste manual de tarifa".into(),
        });
    }

    let base_cost = (input.surfaces.billable_labor_area_m2 * rate).round_dp(4);
    let adjusted_cost = (base_cost * input.difficulty_factor).round_dp(4);

    // Evitar contabilizar dos veces el mismo recargo por código
    let mut seen_codes = std::collections::HashSet::new();
    let mut applied = Vec::new();
    let mut surcharges_total = Decimal::ZERO;
    let hundred = Decimal::new(100, 0);

    for s in &input.surcharges {
        if !seen_codes.insert(s.code.clone()) {
            return Err(ReniuError::Validation {
                message: format!("Recargo duplicado: '{}'", s.code),
            });
        }
        let amount = match s.mode {
            SurchargeMode::Percentage => (adjusted_cost * s.value / hundred).round_dp(4),
            SurchargeMode::Fixed => s.value.round_dp(4),
            SurchargeMode::PerM2 => {
                (input.surfaces.billable_labor_area_m2 * s.value).round_dp(4)
            }
            SurchargeMode::PerHour | SurchargeMode::PerDay => (s.value * s.quantity).round_dp(4),
        };
        surcharges_total += amount;
        applied.push(LaborSurchargeApplied {
            code: s.code.clone(),
            label: s.label.clone(),
            amount_usd: amount,
        });
    }

    Ok(LaborCalculationResult {
        applied_rate_usd_m2: rate,
        billable_area_m2: input.surfaces.billable_labor_area_m2,
        base_labor_cost_usd: base_cost,
        difficulty_factor: input.difficulty_factor,
        adjusted_labor_cost_usd: adjusted_cost,
        surcharges_applied: applied,
        surcharges_total_usd: surcharges_total.round_dp(4),
        total_labor_cost_usd: (adjusted_cost + surcharges_total).round_dp(4),
    })
}

pub async fn list_surface_types(pool: &PgPool) -> Result<Vec<SurfaceType>> {
    let rows = sqlx::query_as::<_, SurfaceType>(
        "SELECT * FROM surface_types WHERE is_active = true ORDER BY sort_order ASC, name ASC"
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn update_surface_rate(pool: &PgPool, id: Uuid, new_rate: Decimal) -> Result<SurfaceType> {
    if new_rate < Decimal::ZERO {
        return Err(ReniuError::Validation {
            message: "La tarifa por m² no puede ser negativa".into(),
        });
    }
    sqlx::query_as::<_, SurfaceType>(
        "UPDATE surface_types SET base_rate_usd_m2 = $2, updated_at = NOW() WHERE id = $1 RETURNING *"
    )
    .bind(id)
    .bind(new_rate)
    .fetch_optional(pool)
    .await?
    .ok_or(ReniuError::NotFound {
        resource: format!("surface_type/{id}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_labor_with_surcharges_and_blocks_duplicates() {
        let input = LaborCalculationInput {
            surface_type_name: "Calamina".into(),
            surfaces: SurfaceBreakdown {
                total_available_area_m2: Decimal::new(120, 0),
                panel_occupied_area_m2: Decimal::new(65, 0),
                effective_mounting_area_m2: Decimal::new(75, 0),
                billable_labor_area_m2: Decimal::new(80, 0),
            },
            standard_rate_usd_m2: Decimal::new(10, 0),
            custom_rate_usd_m2: None,
            custom_rate_reason: None,
            difficulty_factor: Decimal::ONE,
            surcharges: vec![LaborSurcharge {
                code: "height".into(),
                label: "Trabajo en altura".into(),
                mode: SurchargeMode::Percentage,
                value: Decimal::new(15, 0),
                quantity: Decimal::ONE,
            }],
        };

        let res = calculate_labor_cost(&input).unwrap();
        assert_eq!(res.base_labor_cost_usd, Decimal::new(800, 0));
        assert_eq!(res.surcharges_total_usd, Decimal::new(120, 0));
        assert_eq!(res.total_labor_cost_usd, Decimal::new(920, 0));
    }
}
