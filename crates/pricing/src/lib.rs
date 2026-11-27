// RENIU Solar Platform — Pricing crate
// Precios, márgenes, markups, costos adicionales y versionado económico

use reniu_core::{ReniuError, Result};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Métricas económicas calculadas con precisión decimal exacta
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginBreakdown {
    pub total_cost_usd: Decimal,
    pub sale_price_usd: Decimal,
    pub profit_usd: Decimal,
    /// Margen (%) = (Utilidad / Precio de venta) × 100
    pub margin_pct: Decimal,
    /// Markup (%) = (Utilidad / Costo total) × 100
    pub markup_pct: Decimal,
}

/// Calcular utilidad, margen sobre venta y markup sobre costo
/// Regla de especificación §10.2: no confundir margen con markup.
pub fn calculate_margin_breakdown(total_cost_usd: Decimal, sale_price_usd: Decimal) -> Result<MarginBreakdown> {
    if total_cost_usd < Decimal::ZERO || sale_price_usd < Decimal::ZERO {
        return Err(ReniuError::Validation {
            message: "Los montos de costo y venta no pueden ser negativos".into(),
        });
    }

    let hundred = Decimal::new(100, 0);
    let profit = sale_price_usd - total_cost_usd;

    let margin_pct = if sale_price_usd > Decimal::ZERO {
        ((profit / sale_price_usd) * hundred).round_dp(2)
    } else {
        Decimal::ZERO
    };

    let markup_pct = if total_cost_usd > Decimal::ZERO {
        ((profit / total_cost_usd) * hundred).round_dp(2)
    } else {
        Decimal::ZERO
    };

    Ok(MarginBreakdown {
        total_cost_usd,
        sale_price_usd,
        profit_usd: profit.round_dp(4),
        margin_pct,
        markup_pct,
    })
}

/// Calcular precio de venta dado un costo y un margen deseado sobre venta (%)
/// Precio venta = Costo / (1 - Margen/100)
pub fn price_from_target_margin(cost_usd: Decimal, target_margin_pct: Decimal) -> Result<Decimal> {
    let hundred = Decimal::new(100, 0);
    if target_margin_pct < Decimal::ZERO || target_margin_pct >= hundred {
        return Err(ReniuError::Validation {
            message: "El margen objetivo debe estar entre 0% y <100%".into(),
        });
    }
    let factor = Decimal::ONE - (target_margin_pct / hundred);
    Ok((cost_usd / factor).round_dp(4))
}

/// Calcular precio de venta dado un costo y un markup (%)
/// Precio venta = Costo × (1 + Markup/100)
pub fn price_from_markup(cost_usd: Decimal, markup_pct: Decimal) -> Result<Decimal> {
    if markup_pct < Decimal::ZERO {
        return Err(ReniuError::Validation {
            message: "El markup no puede ser negativo".into(),
        });
    }
    let hundred = Decimal::new(100, 0);
    Ok((cost_usd * (Decimal::ONE + markup_pct / hundred)).round_dp(4))
}

/// Tipos de costos adicionales configurables (§10.3)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AdditionalCostMode {
    Fixed,
    PerUnit,
    PerM2,
    Percentage,
    PerDay,
    PerDistanceKm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdditionalCostItem {
    pub name: String,
    pub category: String, // transporte, ingeniería, instalación, materiales_auxiliares, herramientas, externos, otros
    pub mode: AdditionalCostMode,
    pub rate_usd: Decimal,
    pub quantity: Decimal,
}

impl AdditionalCostItem {
    pub fn total_usd(&self, base_subtotal_usd: Decimal) -> Decimal {
        match self.mode {
            AdditionalCostMode::Fixed => self.rate_usd,
            AdditionalCostMode::PerUnit
            | AdditionalCostMode::PerM2
            | AdditionalCostMode::PerDay
            | AdditionalCostMode::PerDistanceKm => (self.rate_usd * self.quantity).round_dp(4),
            AdditionalCostMode::Percentage => {
                (base_subtotal_usd * self.rate_usd / Decimal::new(100, 0)).round_dp(4)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn margin_vs_markup_are_distinct() {
        let b = calculate_margin_breakdown(Decimal::new(80, 0), Decimal::new(100, 0)).unwrap();
        assert_eq!(b.profit_usd, Decimal::new(20, 0));
        assert_eq!(b.margin_pct, Decimal::new(2000, 2)); // 20.00%
        assert_eq!(b.markup_pct, Decimal::new(2500, 2)); // 25.00%
    }

    #[test]
    fn price_from_margin_matches() {
        let p = price_from_target_margin(Decimal::new(80, 0), Decimal::new(20, 0)).unwrap();
        assert_eq!(p, Decimal::new(100, 0));
    }
}
