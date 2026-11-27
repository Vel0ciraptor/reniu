// RENIU Solar Platform — Excel Import crate
// Lectura de XLSX/XLS/CSV con calamine, mapeo de columnas, validación, detección de duplicados y preview

use calamine::{open_workbook_auto, Data, Reader};
use reniu_catalog::{create_catalog_version, create_product, update_product, CreateProduct, Product, UpdateProduct};
use reniu_core::{ReniuError, Result};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgPool;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::str::FromStr;
use time::OffsetDateTime;
use uuid::Uuid;

// ─── Modelos ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ExcelImport {
    pub id: Uuid,
    pub file_name: String,
    pub file_path: String,
    pub file_size: Option<i64>,
    pub catalog_version_id: Option<Uuid>,
    pub status: String,
    pub total_rows: Option<i32>,
    pub new_rows: Option<i32>,
    pub updated_rows: Option<i32>,
    pub rejected_rows: Option<i32>,
    pub errors_json: Option<serde_json::Value>,
    pub imported_by: Option<Uuid>,
    pub started_at: Option<OffsetDateTime>,
    pub completed_at: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetInfo {
    pub name: String,
    pub headers: Vec<String>,
    pub row_count: usize,
    pub sample_rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnMapping {
    pub excel_column: String,
    /// Campos soportados: sku, name, brand, model, category, supplier, description, unit, cost_price, sale_price, power_w, voltage_v
    pub internal_field: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowValidationError {
    pub row_number: usize,
    pub sku: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedImportRow {
    pub row_number: usize,
    pub sku: Option<String>,
    pub name: String,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub category_name: Option<String>,
    pub supplier_name: Option<String>,
    pub description: Option<String>,
    pub unit: String,
    pub cost_price: Option<Decimal>,
    pub sale_price: Option<Decimal>,
    pub specifications: serde_json::Value,
    pub action: String, // "new" | "update" | "unchanged"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportValidationReport {
    pub total_rows: usize,
    pub new_products: Vec<ParsedImportRow>,
    pub modified_products: Vec<ParsedImportRow>,
    pub unchanged_count: usize,
    pub errors: Vec<RowValidationError>,
}

// ─── Lectura de Excel con calamine ────────────────────────────────────────────

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => {
            if f.fract() == 0.0 {
                format!("{:.0}", f)
            } else {
                f.to_string()
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("ERR:{e:?}"),
    }
}

/// Inspeccionar un archivo Excel/XLS/XLSX: listar hojas, encabezados y primeras filas
pub fn inspect_workbook(path: &Path) -> Result<Vec<SheetInfo>> {
    let mut workbook = open_workbook_auto(path).map_err(|e| ReniuError::Validation {
        message: format!("No se pudo leer el archivo Excel: {e}"),
    })?;

    let sheet_names = workbook.sheet_names().to_vec();
    let mut sheets = Vec::with_capacity(sheet_names.len());

    for name in sheet_names {
        if let Ok(range) = workbook.worksheet_range(&name) {
            let mut rows_iter = range.rows();
            let headers: Vec<String> = rows_iter
                .next()
                .map(|r| r.iter().map(cell_to_string).collect())
                .unwrap_or_default();

            let mut sample_rows = Vec::new();
            let mut count = 0usize;
            for r in rows_iter {
                count += 1;
                if sample_rows.len() < 10 {
                    sample_rows.push(r.iter().map(cell_to_string).collect());
                }
            }

            sheets.push(SheetInfo {
                name,
                headers,
                row_count: count,
                sample_rows,
            });
        }
    }

    Ok(sheets)
}

/// Validar registros de una hoja usando un mapeo de columnas y compararlos con el catálogo actual
pub async fn validate_import(
    pool: &PgPool,
    path: &Path,
    sheet_name: &str,
    mappings: &[ColumnMapping],
) -> Result<ImportValidationReport> {
    let mut workbook = open_workbook_auto(path).map_err(|e| ReniuError::Validation {
        message: format!("Error abriendo archivo Excel: {e}"),
    })?;

    let range = workbook.worksheet_range(sheet_name).map_err(|e| ReniuError::Validation {
        message: format!("Hoja '{sheet_name}' no encontrada o inválida: {e}"),
    })?;

    let mut rows_iter = range.rows();
    let headers: Vec<String> = rows_iter
        .next()
        .map(|r| r.iter().map(cell_to_string).collect())
        .unwrap_or_default();

    // Índice de columna Excel -> campo interno
    let mut col_index_map: HashMap<usize, &str> = HashMap::new();
    for m in mappings {
        if let Some(idx) = headers.iter().position(|h| h.eq_ignore_ascii_case(&m.excel_column)) {
            col_index_map.insert(idx, m.internal_field.as_str());
        }
    }

    // Cargar SKUs existentes para detectar nuevos vs modificados
    let existing_products = sqlx::query_as::<_, Product>("SELECT * FROM products")
        .fetch_all(pool)
        .await?;
    let existing_by_sku: HashMap<String, Product> = existing_products
        .into_iter()
        .filter_map(|p| p.sku.clone().map(|sku| (sku.to_uppercase(), p)))
        .collect();

    let mut seen_skus: HashSet<String> = HashSet::new();
    let mut new_products = Vec::new();
    let mut modified_products = Vec::new();
    let mut unchanged_count = 0usize;
    let mut errors = Vec::new();
    let mut total_rows = 0usize;

    for (idx, row) in rows_iter.enumerate() {
        let row_num = idx + 2; // 1-indexed + header
        let values: Vec<String> = row.iter().map(cell_to_string).collect();
        if values.iter().all(|v| v.is_empty()) {
            continue;
        }
        total_rows += 1;

        let mut fields: HashMap<&str, String> = HashMap::new();
        let mut extra_specs = serde_json::Map::new();

        for (col_idx, field_name) in &col_index_map {
            let val = values.get(*col_idx).cloned().unwrap_or_default();
            if val.is_empty() {
                continue;
            }
            match *field_name {
                "sku" | "name" | "brand" | "model" | "category" | "supplier" | "description"
                | "unit" | "cost_price" | "sale_price" => {
                    fields.insert(*field_name, val);
                }
                other => {
                    extra_specs.insert(other.to_string(), json!(val));
                }
            }
        }

        let sku = fields.get("sku").cloned().filter(|s| !s.is_empty());
        let name = fields.get("name").cloned().unwrap_or_default();

        if name.trim().is_empty() {
            errors.push(RowValidationError {
                row_number: row_num,
                sku,
                message: "Nombre del producto obligatorio".into(),
            });
            continue;
        }

        if let Some(ref s) = sku {
            let key = s.to_uppercase();
            if !seen_skus.insert(key) {
                errors.push(RowValidationError {
                    row_number: row_num,
                    sku: sku.clone(),
                    message: format!("SKU duplicado dentro del archivo: {s}"),
                });
                continue;
            }
        }

        let parse_decimal = |key: &str| -> std::result::Result<Option<Decimal>, String> {
            match fields.get(key) {
                None => Ok(None),
                Some(raw) => {
                    let cleaned = raw.replace(['$', ',', ' '], "");
                    let d = Decimal::from_str(&cleaned)
                        .map_err(|_| format!("Valor numérico inválido en {key}: '{raw}'"))?;
                    if d < Decimal::ZERO {
                        return Err(format!("El campo {key} no puede ser negativo: {d}"));
                    }
                    Ok(Some(d))
                }
            }
        };

        let cost_price = match parse_decimal("cost_price") {
            Ok(v) => v,
            Err(msg) => {
                errors.push(RowValidationError { row_number: row_num, sku, message: msg });
                continue;
            }
        };

        let sale_price = match parse_decimal("sale_price") {
            Ok(v) => v,
            Err(msg) => {
                errors.push(RowValidationError { row_number: row_num, sku, message: msg });
                continue;
            }
        };

        let unit = fields.get("unit").cloned().unwrap_or_else(|| "ud".into());
        let specs = serde_json::Value::Object(extra_specs);

        let existing = sku
            .as_ref()
            .and_then(|s| existing_by_sku.get(&s.to_uppercase()));

        match existing {
            None => {
                new_products.push(ParsedImportRow {
                    row_number: row_num,
                    sku,
                    name,
                    brand: fields.get("brand").cloned(),
                    model: fields.get("model").cloned(),
                    category_name: fields.get("category").cloned(),
                    supplier_name: fields.get("supplier").cloned(),
                    description: fields.get("description").cloned(),
                    unit,
                    cost_price,
                    sale_price,
                    specifications: specs,
                    action: "new".into(),
                });
            }
            Some(prev) => {
                let changed = prev.name != name
                    || prev.sale_price != sale_price
                    || prev.cost_price != cost_price
                    || prev.brand != fields.get("brand").cloned()
                    || prev.model != fields.get("model").cloned();
                if changed {
                    modified_products.push(ParsedImportRow {
                        row_number: row_num,
                        sku,
                        name,
                        brand: fields.get("brand").cloned(),
                        model: fields.get("model").cloned(),
                        category_name: fields.get("category").cloned(),
                        supplier_name: fields.get("supplier").cloned(),
                        description: fields.get("description").cloned(),
                        unit,
                        cost_price,
                        sale_price,
                        specifications: specs,
                        action: "update".into(),
                    });
                } else {
                    unchanged_count += 1;
                }
            }
        }
    }

    Ok(ImportValidationReport {
        total_rows,
        new_products,
        modified_products,
        unchanged_count,
        errors,
    })
}

/// Confirmar importación validada: crea una nueva versión de catálogo y aplica cambios
pub async fn confirm_import(
    pool: &PgPool,
    import_id: Uuid,
    version_label: &str,
    report: &ImportValidationReport,
    user_id: Uuid,
) -> Result<Uuid> {
    let version = create_catalog_version(
        pool,
        version_label,
        Some(&format!("Importación Excel #{import_id}")),
        user_id,
    )
    .await?;

    // Mapear nombres de categoría -> UUID
    let categories = reniu_catalog::list_categories(pool).await?;
    let cat_map: HashMap<String, Uuid> = categories
        .into_iter()
        .map(|c| (c.name.to_lowercase(), c.id))
        .collect();

    for row in &report.new_products {
        let cat_id = row
            .category_name
            .as_ref()
            .and_then(|c| cat_map.get(&c.to_lowercase()).copied());

        create_product(
            pool,
            &CreateProduct {
                sku: row.sku.clone(),
                name: row.name.clone(),
                brand: row.brand.clone(),
                model: row.model.clone(),
                category_id: cat_id,
                supplier_id: None,
                description: row.description.clone(),
                unit: Some(row.unit.clone()),
                cost_price: row.cost_price,
                sale_price: row.sale_price,
                specifications: Some(row.specifications.clone()),
            },
            user_id,
            "excel_import",
            Some(version.id),
        )
        .await?;
    }

    for row in &report.modified_products {
        if let Some(ref sku) = row.sku {
            if let Some(existing) = sqlx::query_as::<_, Product>("SELECT * FROM products WHERE UPPER(sku) = UPPER($1)")
                .bind(sku)
                .fetch_optional(pool)
                .await?
            {
                let cat_id = row
                    .category_name
                    .as_ref()
                    .and_then(|c| cat_map.get(&c.to_lowercase()).copied());

                update_product(
                    pool,
                    existing.id,
                    &UpdateProduct {
                        sku: None,
                        name: Some(row.name.clone()),
                        brand: row.brand.clone(),
                        model: row.model.clone(),
                        category_id: cat_id,
                        supplier_id: None,
                        description: row.description.clone(),
                        unit: Some(row.unit.clone()),
                        cost_price: row.cost_price,
                        sale_price: row.sale_price,
                        specifications: Some(row.specifications.clone()),
                        is_active: None,
                        is_discontinued: None,
                        change_notes: Some(format!("Actualización por Excel versión {version_label}")),
                    },
                    user_id,
                    "excel_import",
                )
                .await?;
            }
        }
    }

    sqlx::query(
        "UPDATE excel_imports SET
            catalog_version_id = $2,
            status = 'completed',
            total_rows = $3,
            new_rows = $4,
            updated_rows = $5,
            rejected_rows = $6,
            errors_json = $7,
            completed_at = NOW()
         WHERE id = $1"
    )
    .bind(import_id)
    .bind(version.id)
    .bind(report.total_rows as i32)
    .bind(report.new_products.len() as i32)
    .bind(report.modified_products.len() as i32)
    .bind(report.errors.len() as i32)
    .bind(serde_json::to_value(&report.errors).unwrap_or(json!([])))
    .execute(pool)
    .await?;

    Ok(version.id)
}
