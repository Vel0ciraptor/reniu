// RENIU Solar Platform — Catalog crate
// Productos, categorías, proveedores, historial de precios y versiones de catálogo

use reniu_core::{ReniuError, Result};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

// ─── Modelos ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ProductCategory {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Supplier {
    pub id: Uuid,
    pub name: String,
    pub country: Option<String>,
    pub contact: Option<String>,
    pub notes: Option<String>,
    pub is_active: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Product {
    pub id: Uuid,
    pub sku: Option<String>,
    pub name: String,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub category_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub description: Option<String>,
    pub unit: String,
    /// Costo de adquisición (interno: NO exponer a vendedores)
    pub cost_price: Option<Decimal>,
    /// Precio de venta al público en USD
    pub sale_price: Option<Decimal>,
    pub currency: String,
    pub specifications: Option<Value>,
    pub photo_path: Option<String>,
    pub datasheet_path: Option<String>,
    pub is_active: bool,
    pub is_discontinued: bool,
    pub catalog_version_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// Vista pública/comercial de producto (sin cost_price para vendedores)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductCommercialView {
    pub id: Uuid,
    pub sku: Option<String>,
    pub name: String,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub category_id: Option<Uuid>,
    pub description: Option<String>,
    pub unit: String,
    pub sale_price: Option<Decimal>,
    pub currency: String,
    pub specifications: Option<Value>,
    pub photo_path: Option<String>,
    pub datasheet_path: Option<String>,
    pub is_active: bool,
}

impl From<Product> for ProductCommercialView {
    fn from(p: Product) -> Self {
        Self {
            id: p.id,
            sku: p.sku,
            name: p.name,
            brand: p.brand,
            model: p.model,
            category_id: p.category_id,
            description: p.description,
            unit: p.unit,
            sale_price: p.sale_price,
            currency: p.currency,
            specifications: p.specifications,
            photo_path: p.photo_path,
            datasheet_path: p.datasheet_path,
            is_active: p.is_active,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ProductPriceHistory {
    pub id: Uuid,
    pub product_id: Uuid,
    pub old_cost_price: Option<Decimal>,
    pub new_cost_price: Option<Decimal>,
    pub old_sale_price: Option<Decimal>,
    pub new_sale_price: Option<Decimal>,
    pub change_source: Option<String>,
    pub catalog_version_id: Option<Uuid>,
    pub changed_by: Option<Uuid>,
    pub changed_at: OffsetDateTime,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CatalogVersion {
    pub id: Uuid,
    pub version: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProduct {
    pub sku: Option<String>,
    pub name: String,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub category_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub description: Option<String>,
    pub unit: Option<String>,
    pub cost_price: Option<Decimal>,
    pub sale_price: Option<Decimal>,
    pub specifications: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProduct {
    pub sku: Option<String>,
    pub name: Option<String>,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub category_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub description: Option<String>,
    pub unit: Option<String>,
    pub cost_price: Option<Decimal>,
    pub sale_price: Option<Decimal>,
    pub specifications: Option<Value>,
    pub is_active: Option<bool>,
    pub is_discontinued: Option<bool>,
    pub change_notes: Option<String>,
}

// ─── Funciones de negocio ─────────────────────────────────────────────────────

pub async fn list_categories(pool: &PgPool) -> Result<Vec<ProductCategory>> {
    let cats = sqlx::query_as::<_, ProductCategory>(
        "SELECT * FROM product_categories ORDER BY sort_order ASC, name ASC"
    )
    .fetch_all(pool)
    .await?;
    Ok(cats)
}

pub async fn list_products(
    pool: &PgPool,
    category_id: Option<Uuid>,
    search: Option<&str>,
    only_active: bool,
) -> Result<Vec<Product>> {
    let pattern = search.map(|s| format!("%{}%", s.trim()));
    let products = sqlx::query_as::<_, Product>(
        "SELECT * FROM products
         WHERE ($1::uuid IS NULL OR category_id = $1)
           AND ($2::text IS NULL OR name ILIKE $2 OR sku ILIKE $2 OR brand ILIKE $2 OR model ILIKE $2)
           AND ($3 = false OR (is_active = true AND is_discontinued = false))
         ORDER BY name ASC"
    )
    .bind(category_id)
    .bind(pattern)
    .bind(only_active)
    .fetch_all(pool)
    .await?;
    Ok(products)
}

pub async fn get_product(pool: &PgPool, id: Uuid) -> Result<Product> {
    sqlx::query_as::<_, Product>("SELECT * FROM products WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or(ReniuError::NotFound {
            resource: format!("product/{id}"),
        })
}

pub async fn create_product(
    pool: &PgPool,
    data: &CreateProduct,
    user_id: Uuid,
    change_source: &str,
    catalog_version_id: Option<Uuid>,
) -> Result<Product> {
    if data.name.trim().is_empty() {
        return Err(ReniuError::Validation {
            message: "El nombre del producto es obligatorio".into(),
        });
    }
    if let Some(cost) = data.cost_price {
        if cost < Decimal::ZERO {
            return Err(ReniuError::Validation {
                message: "El precio de adquisición no puede ser negativo".into(),
            });
        }
    }
    if let Some(sale) = data.sale_price {
        if sale < Decimal::ZERO {
            return Err(ReniuError::Validation {
                message: "El precio de venta no puede ser negativo".into(),
            });
        }
    }

    let mut tx = pool.begin().await?;

    let product = sqlx::query_as::<_, Product>(
        "INSERT INTO products (
            id, sku, name, brand, model, category_id, supplier_id, description,
            unit, cost_price, sale_price, currency, specifications,
            catalog_version_id, created_by
        ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,'USD',$12,$13,$14)
        RETURNING *"
    )
    .bind(Uuid::new_v4())
    .bind(&data.sku)
    .bind(data.name.trim())
    .bind(&data.brand)
    .bind(&data.model)
    .bind(data.category_id)
    .bind(data.supplier_id)
    .bind(&data.description)
    .bind(data.unit.as_deref().unwrap_or("ud"))
    .bind(data.cost_price)
    .bind(data.sale_price)
    .bind(&data.specifications)
    .bind(catalog_version_id)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await?;

    if data.cost_price.is_some() || data.sale_price.is_some() {
        sqlx::query(
            "INSERT INTO product_price_history (
                id, product_id, old_cost_price, new_cost_price, old_sale_price, new_sale_price,
                change_source, catalog_version_id, changed_by, notes
            ) VALUES ($1,$2,NULL,$3,NULL,$4,$5,$6,$7,$8)"
        )
        .bind(Uuid::new_v4())
        .bind(product.id)
        .bind(product.cost_price)
        .bind(product.sale_price)
        .bind(change_source)
        .bind(catalog_version_id)
        .bind(user_id)
        .bind("Creación inicial de producto")
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(product)
}

pub async fn update_product(
    pool: &PgPool,
    id: Uuid,
    data: &UpdateProduct,
    user_id: Uuid,
    change_source: &str,
) -> Result<Product> {
    let existing = get_product(pool, id).await?;

    if let Some(cost) = data.cost_price {
        if cost < Decimal::ZERO {
            return Err(ReniuError::Validation {
                message: "El costo no puede ser negativo".into(),
            });
        }
    }
    if let Some(sale) = data.sale_price {
        if sale < Decimal::ZERO {
            return Err(ReniuError::Validation {
                message: "El precio de venta no puede ser negativo".into(),
            });
        }
    }

    let new_cost = data.cost_price.or(existing.cost_price);
    let new_sale = data.sale_price.or(existing.sale_price);
    let price_changed = new_cost != existing.cost_price || new_sale != existing.sale_price;

    let mut tx = pool.begin().await?;

    let updated = sqlx::query_as::<_, Product>(
        "UPDATE products SET
            sku = COALESCE($2, sku),
            name = COALESCE($3, name),
            brand = COALESCE($4, brand),
            model = COALESCE($5, model),
            category_id = COALESCE($6, category_id),
            supplier_id = COALESCE($7, supplier_id),
            description = COALESCE($8, description),
            unit = COALESCE($9, unit),
            cost_price = $10,
            sale_price = $11,
            specifications = COALESCE($12, specifications),
            is_active = COALESCE($13, is_active),
            is_discontinued = COALESCE($14, is_discontinued),
            updated_at = NOW()
         WHERE id = $1
         RETURNING *"
    )
    .bind(id)
    .bind(&data.sku)
    .bind(&data.name)
    .bind(&data.brand)
    .bind(&data.model)
    .bind(data.category_id)
    .bind(data.supplier_id)
    .bind(&data.description)
    .bind(&data.unit)
    .bind(new_cost)
    .bind(new_sale)
    .bind(&data.specifications)
    .bind(data.is_active)
    .bind(data.is_discontinued)
    .fetch_one(&mut *tx)
    .await?;

    if price_changed {
        sqlx::query(
            "INSERT INTO product_price_history (
                id, product_id, old_cost_price, new_cost_price, old_sale_price, new_sale_price,
                change_source, catalog_version_id, changed_by, notes
            ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)"
        )
        .bind(Uuid::new_v4())
        .bind(id)
        .bind(existing.cost_price)
        .bind(new_cost)
        .bind(existing.sale_price)
        .bind(new_sale)
        .bind(change_source)
        .bind(updated.catalog_version_id)
        .bind(user_id)
        .bind(data.change_notes.as_deref().unwrap_or("Actualización de precio"))
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(updated)
}

pub async fn list_price_history(pool: &PgPool, product_id: Option<Uuid>) -> Result<Vec<ProductPriceHistory>> {
    let rows = if let Some(pid) = product_id {
        sqlx::query_as::<_, ProductPriceHistory>(
            "SELECT * FROM product_price_history WHERE product_id = $1 ORDER BY changed_at DESC LIMIT 200"
        )
        .bind(pid)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, ProductPriceHistory>(
            "SELECT * FROM product_price_history ORDER BY changed_at DESC LIMIT 200"
        )
        .fetch_all(pool)
        .await?
    };
    Ok(rows)
}

pub async fn list_catalog_versions(pool: &PgPool) -> Result<Vec<CatalogVersion>> {
    let versions = sqlx::query_as::<_, CatalogVersion>(
        "SELECT * FROM catalog_versions ORDER BY created_at DESC"
    )
    .fetch_all(pool)
    .await?;
    Ok(versions)
}

pub async fn create_catalog_version(
    pool: &PgPool,
    version: &str,
    description: Option<&str>,
    created_by: Uuid,
) -> Result<CatalogVersion> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE catalog_versions SET is_active = false WHERE is_active = true")
        .execute(&mut *tx)
        .await?;

    let ver = sqlx::query_as::<_, CatalogVersion>(
        "INSERT INTO catalog_versions (id, version, description, is_active, created_by)
         VALUES ($1, $2, $3, true, $4)
         RETURNING *"
    )
    .bind(Uuid::new_v4())
    .bind(version)
    .bind(description)
    .bind(created_by)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(ver)
}
