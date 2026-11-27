// RENIU Solar Platform — Engineering crate
// Versionado de cálculos, validación técnica, bloqueo de incompatibilidades

use reniu_core::{ReniuError, Result};
use reniu_solar_engine::compatibility::{check_panel_inverter, CompatibilityResult};
use reniu_solar_engine::{Inverter, SolarPanel};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SolarCalculationRecord {
    pub id: Uuid,
    pub project_id: Uuid,
    pub system_type: String,
    pub version: i32,
    pub input_data: Value,
    pub result_data: Value,
    pub engine_version: String,
    pub validation_status: String,
    pub validated_by: Option<Uuid>,
    pub validated_at: Option<OffsetDateTime>,
    pub validation_notes: Option<String>,
    pub calculated_by: Option<Uuid>,
    pub calculated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnicalValidationOutcome {
    pub can_approve: bool,
    pub status: String, // "approved" | "needs_review" | "rejected"
    pub compatibility: CompatibilityResult,
    pub missing_specs: Vec<String>,
}

/// Validar especificaciones completas antes de aprobar técnicamente (§13.5, §14.4).
/// Si falta alguna especificación técnica, NO asumir compatibilidad.
pub fn validate_panel_and_inverter(
    panel: &SolarPanel,
    inverter: &Inverter,
    panels_per_string: u32,
    num_strings: u32,
) -> TechnicalValidationOutcome {
    let mut missing = Vec::new();
    if panel.voc_v <= 0.0 || panel.vmp_v <= 0.0 || panel.isc_a <= 0.0 || panel.imp_a <= 0.0 {
        missing.push("Especificaciones eléctricas del panel incompletas (Voc/Vmp/Isc/Imp)".into());
    }
    if inverter.max_input_voltage_v <= 0.0
        || inverter.mppt_max_v <= 0.0
        || inverter.max_input_current_a <= 0.0
    {
        missing.push("Especificaciones eléctricas del inversor incompletas (MPPT/Vmax/Imax)".into());
    }

    if !missing.is_empty() {
        return TechnicalValidationOutcome {
            can_approve: false,
            status: "needs_review".into(),
            compatibility: CompatibilityResult {
                is_compatible: false,
                errors: missing.clone(),
                warnings: vec![],
            },
            missing_specs: missing,
        };
    }

    let compat = check_panel_inverter(panel, inverter, panels_per_string, num_strings);
    let can_approve = compat.is_compatible;
    let status = if can_approve { "approved" } else { "rejected" }.into();

    TechnicalValidationOutcome {
        can_approve,
        status,
        compatibility: compat,
        missing_specs: vec![],
    }
}

/// Guardar una nueva versión de cálculo (nunca sobrescribe versiones previas §13.6)
pub async fn save_calculation_version(
    pool: &PgPool,
    project_id: Uuid,
    system_type: &str,
    input_data: Value,
    result_data: Value,
    calculated_by: Uuid,
) -> Result<SolarCalculationRecord> {
    let next_version: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version), 0) + 1 FROM solar_calculations WHERE project_id = $1"
    )
    .bind(project_id)
    .fetch_one(pool)
    .await?;

    let record = sqlx::query_as::<_, SolarCalculationRecord>(
        "INSERT INTO solar_calculations (
            id, project_id, system_type, version, input_data, result_data,
            engine_version, validation_status, calculated_by
        ) VALUES ($1,$2,$3,$4,$5,$6,'1.0.0','pending',$7)
        RETURNING *"
    )
    .bind(Uuid::new_v4())
    .bind(project_id)
    .bind(system_type)
    .bind(next_version)
    .bind(input_data)
    .bind(result_data)
    .bind(calculated_by)
    .fetch_one(pool)
    .await?;

    Ok(record)
}

/// Aprobar técnicamente un cálculo verificando que no existan incompatibilidades
pub async fn approve_calculation(
    pool: &PgPool,
    calculation_id: Uuid,
    engineer_id: Uuid,
    has_incompatibilities: bool,
    notes: Option<&str>,
) -> Result<SolarCalculationRecord> {
    if has_incompatibilities {
        return Err(ReniuError::Validation {
            message: "No se puede aprobar técnicamente un cálculo con incompatibilidades eléctricas pendientes".into(),
        });
    }

    sqlx::query_as::<_, SolarCalculationRecord>(
        "UPDATE solar_calculations SET
            validation_status = 'approved',
            validated_by = $2,
            validated_at = NOW(),
            validation_notes = $3
         WHERE id = $1
         RETURNING *"
    )
    .bind(calculation_id)
    .bind(engineer_id)
    .bind(notes)
    .fetch_optional(pool)
    .await?
    .ok_or(ReniuError::NotFound {
        resource: format!("solar_calculation/{calculation_id}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_specs_marks_needs_review_and_blocks_approval() {
        let panel = SolarPanel {
            name: "Sin ficha".into(),
            power_wp: 550.0,
            voc_v: 0.0,
            vmp_v: 0.0,
            isc_a: 0.0,
            imp_a: 0.0,
            temp_coeff_pmax: 0.0,
            efficiency_pct: 0.0,
            width_m: 1.1,
            height_m: 2.2,
        };
        let inv = Inverter {
            name: "Inv".into(),
            rated_power_w: 5000.0,
            max_dc_power_w: 6500.0,
            mppt_min_v: 150.0,
            mppt_max_v: 550.0,
            max_input_current_a: 26.0,
            max_input_voltage_v: 600.0,
            efficiency_pct: 97.0,
            num_mppt: 2,
            max_strings_per_mppt: 1,
            output_voltage_v: 220.0,
            output_frequency_hz: 50.0,
        };
        let res = validate_panel_and_inverter(&panel, &inv, 8, 1);
        assert!(!res.can_approve);
        assert_eq!(res.status, "needs_review");
        assert!(!res.missing_specs.is_empty());
    }
}
