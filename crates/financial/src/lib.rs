// RENIU Solar Platform — Financial Analysis crate
// VAN, TIR, ROI, retorno simple, flujo de caja y 3 escenarios explícitos

use reniu_core::{ReniuError, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioKind {
    Conservative,
    Expected,
    Optimistic,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialAssumptions {
    pub scenario: ScenarioKind,
    /// Tasa de descuento anual para VAN (ej: 0.08 = 8%)
    pub discount_rate_annual: f64,
    /// Degradación anual de paneles (ej: 0.005 = 0.5%)
    pub annual_degradation: f64,
    /// Incremento anual estimado de tarifa eléctrica (ej: 0.02 = 2%)
    pub annual_tariff_escalation: f64,
    /// Costo anual de mantenimiento como % de la inversión o monto fijo USD
    pub annual_maintenance_usd: f64,
    /// Fracción de la generación autoconsumida directamente (0.0 - 1.0)
    /// Regla §16.4: no asumir que cada kWh producido equivale a un kWh ahorrado.
    pub self_consumption_ratio: f64,
    /// Tarifa de energía comprada (USD/kWh)
    pub grid_purchase_tariff_usd_kwh: f64,
    /// Tarifa reconocida por excedentes exportados a red (USD/kWh), puede ser 0.0
    pub export_tariff_usd_kwh: f64,
    /// Año de reposición de baterías (si aplica), 0 si no aplica
    pub battery_replacement_year: u32,
    pub battery_replacement_cost_usd: f64,
    /// Vida útil considerada en años (típicamente 25)
    pub lifetime_years: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialInput {
    pub initial_investment_usd: f64,
    pub year1_production_kwh: f64,
    pub annual_consumption_kwh: f64,
    pub assumptions: FinancialAssumptions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YearlyCashFlow {
    pub year: u32,
    pub production_kwh: f64,
    pub self_consumed_kwh: f64,
    pub exported_kwh: f64,
    pub grid_purchased_kwh: f64,
    pub energy_savings_usd: f64,
    pub maintenance_and_replacement_usd: f64,
    pub net_cash_flow_usd: f64,
    pub cumulative_cash_flow_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialResult {
    pub scenario: ScenarioKind,
    pub initial_investment_usd: f64,
    pub year1_monthly_savings_usd: f64,
    pub year1_annual_savings_usd: f64,
    pub simple_payback_years: Option<f64>,
    pub roi_pct: f64,
    /// Valor Actual Neto (USD)
    pub npv_van_usd: f64,
    /// Tasa Interna de Retorno (%)
    pub irr_tir_pct: Option<f64>,
    pub cash_flows: Vec<YearlyCashFlow>,
}

/// Evaluar un escenario financiero completo
pub fn evaluate_financials(input: &FinancialInput) -> Result<FinancialResult> {
    let inv = input.initial_investment_usd;
    if inv <= 0.0 {
        return Err(ReniuError::Validation {
            message: "La inversión inicial debe ser mayor a cero".into(),
        });
    }
    let years = input.assumptions.lifetime_years.clamp(1, 40);
    let a = &input.assumptions;

    let mut cash_flows = Vec::with_capacity(years as usize);
    let mut cumulative = -inv;
    let mut npv = -inv;
    let mut payback_years: Option<f64> = None;
    let mut total_net_profit = -inv;

    let mut irr_series = Vec::with_capacity((years + 1) as usize);
    irr_series.push(-inv);

    for yr in 1..=years {
        let deg_factor = (1.0 - a.annual_degradation).powi((yr - 1) as i32);
        let prod = input.year1_production_kwh * deg_factor;

        // Autoconsumo limitado tanto por el ratio como por el consumo real
        let self_consumed = (prod * a.self_consumption_ratio.clamp(0.0, 1.0))
            .min(input.annual_consumption_kwh);
        let exported = (prod - self_consumed).max(0.0);
        let grid_purchased = (input.annual_consumption_kwh - self_consumed).max(0.0);

        let tariff_esc = (1.0 + a.annual_tariff_escalation).powi((yr - 1) as i32);
        let buy_rate = a.grid_purchase_tariff_usd_kwh * tariff_esc;
        let export_rate = a.export_tariff_usd_kwh * tariff_esc;

        let savings = self_consumed * buy_rate + exported * export_rate;
        let replacement = if a.battery_replacement_year > 0 && yr == a.battery_replacement_year {
            a.battery_replacement_cost_usd
        } else {
            0.0
        };
        let costs = a.annual_maintenance_usd + replacement;
        let net = savings - costs;

        let prev_cum = cumulative;
        cumulative += net;
        total_net_profit += net;
        irr_series.push(net);

        if payback_years.is_none() && cumulative >= 0.0 && net > 0.0 {
            let fraction = (-prev_cum) / net;
            payback_years = Some(((yr - 1) as f64) + fraction);
        }

        npv += net / (1.0 + a.discount_rate_annual).powi(yr as i32);

        cash_flows.push(YearlyCashFlow {
            year: yr,
            production_kwh: round2(prod),
            self_consumed_kwh: round2(self_consumed),
            exported_kwh: round2(exported),
            grid_purchased_kwh: round2(grid_purchased),
            energy_savings_usd: round2(savings),
            maintenance_and_replacement_usd: round2(costs),
            net_cash_flow_usd: round2(net),
            cumulative_cash_flow_usd: round2(cumulative),
        });
    }

    let year1_annual = cash_flows.first().map(|c| c.energy_savings_usd).unwrap_or(0.0);
    let year1_monthly = round2(year1_annual / 12.0);
    let roi_pct = round2((total_net_profit / inv) * 100.0);
    let irr_tir_pct = compute_irr_pct(&irr_series);

    Ok(FinancialResult {
        scenario: a.scenario.clone(),
        initial_investment_usd: round2(inv),
        year1_monthly_savings_usd: year1_monthly,
        year1_annual_savings_usd: round2(year1_annual),
        simple_payback_years: payback_years.map(round2),
        roi_pct,
        npv_van_usd: round2(npv),
        irr_tir_pct: irr_tir_pct.map(round2),
        cash_flows,
    })
}

/// Evaluar los tres escenarios simultáneamente a partir de supuestos explícitos
pub fn evaluate_three_scenarios(
    initial_investment_usd: f64,
    year1_production_kwh: f64,
    annual_consumption_kwh: f64,
    scenarios: [FinancialAssumptions; 3],
) -> Result<Vec<FinancialResult>> {
    scenarios
        .into_iter()
        .map(|assumptions| {
            evaluate_financials(&FinancialInput {
                initial_investment_usd,
                year1_production_kwh,
                annual_consumption_kwh,
                assumptions,
            })
        })
        .collect()
}

/// Calcular TIR por bisección numérica sobre el flujo de caja
fn compute_irr_pct(flows: &[f64]) -> Option<f64> {
    let mut low = -0.90;
    let mut high = 2.00;
    let npv_at = |r: f64| -> f64 {
        flows
            .iter()
            .enumerate()
            .map(|(t, cf)| cf / (1.0 + r).powi(t as i32))
            .sum()
    };

    let f_low = npv_at(low);
    let f_high = npv_at(high);
    if f_low * f_high > 0.0 {
        return None;
    }

    for _ in 0..80 {
        let mid = (low + high) / 2.0;
        let f_mid = npv_at(mid);
        if f_mid.abs() < 1e-6 {
            return Some(mid * 100.0);
        }
        if f_low * f_mid <= 0.0 {
            high = mid;
        } else {
            low = mid;
        }
    }
    Some(((low + high) / 2.0) * 100.0)
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_van_tir_and_payback() {
        let res = evaluate_financials(&FinancialInput {
            initial_investment_usd: 10000.0,
            year1_production_kwh: 15000.0,
            annual_consumption_kwh: 14000.0,
            assumptions: FinancialAssumptions {
                scenario: ScenarioKind::Expected,
                discount_rate_annual: 0.08,
                annual_degradation: 0.005,
                annual_tariff_escalation: 0.02,
                annual_maintenance_usd: 100.0,
                self_consumption_ratio: 0.85,
                grid_purchase_tariff_usd_kwh: 0.14,
                export_tariff_usd_kwh: 0.04,
                battery_replacement_year: 0,
                battery_replacement_cost_usd: 0.0,
                lifetime_years: 25,
            },
        })
        .unwrap();

        assert!(res.npv_van_usd > 0.0);
        assert!(res.irr_tir_pct.unwrap() > 8.0);
        assert!(res.simple_payback_years.unwrap() > 3.0);
    }
}
