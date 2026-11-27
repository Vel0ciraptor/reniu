// RENIU Solar Platform — Authorization crate
// RBAC: Roles + Permisos granulares

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use reniu_core::{Result, ReniuError};

// ─── Roles del sistema ────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "text")]
pub enum SystemRole {
    Admin,
    Gerencia,
    Ingeniero,
    Vendedor,
}

// ─── Permisos granulares ──────────────────────────────────────────────────────

/// Permisos definidos en la especificación RENIU
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Permission {
    // Trabajadores
    EmployeesCreate,
    EmployeesUpdate,
    EmployeesPublish,
    EmployeesDeactivate,

    // Catálogo
    CatalogView,
    CatalogImport,
    CatalogUpdate,

    // Precios
    PricingViewInternal,
    PricingUpdate,
    PricingApprove,

    // Descuentos
    DiscountsCreate,
    DiscountsApprove,
    DiscountsApply,

    // Cotizaciones
    QuotationsCreate,
    QuotationsUpdate,
    QuotationsApprove,
    QuotationsExport,

    // Administración
    AdminFull,
    AuditView,

    // Ingeniería
    EngineeringCalculate,
    EngineeringApprove,
    EngineeringParams,
}

impl Permission {
    pub fn as_str(&self) -> &'static str {
        match self {
            Permission::EmployeesCreate => "employees.create",
            Permission::EmployeesUpdate => "employees.update",
            Permission::EmployeesPublish => "employees.publish",
            Permission::EmployeesDeactivate => "employees.deactivate",
            Permission::CatalogView => "catalog.view",
            Permission::CatalogImport => "catalog.import",
            Permission::CatalogUpdate => "catalog.update",
            Permission::PricingViewInternal => "pricing.view_internal",
            Permission::PricingUpdate => "pricing.update",
            Permission::PricingApprove => "pricing.approve",
            Permission::DiscountsCreate => "discounts.create",
            Permission::DiscountsApprove => "discounts.approve",
            Permission::DiscountsApply => "discounts.apply",
            Permission::QuotationsCreate => "quotations.create",
            Permission::QuotationsUpdate => "quotations.update",
            Permission::QuotationsApprove => "quotations.approve",
            Permission::QuotationsExport => "quotations.export",
            Permission::AdminFull => "admin.full",
            Permission::AuditView => "audit.view",
            Permission::EngineeringCalculate => "engineering.calculate",
            Permission::EngineeringApprove => "engineering.approve",
            Permission::EngineeringParams => "engineering.params",
        }
    }

    /// Permisos por defecto para cada rol
    pub fn for_role(role: &SystemRole) -> Vec<Permission> {
        match role {
            SystemRole::Admin => vec![
                Permission::AdminFull,
                Permission::EmployeesCreate, Permission::EmployeesUpdate,
                Permission::EmployeesPublish, Permission::EmployeesDeactivate,
                Permission::CatalogView, Permission::CatalogImport, Permission::CatalogUpdate,
                Permission::PricingViewInternal, Permission::PricingUpdate, Permission::PricingApprove,
                Permission::DiscountsCreate, Permission::DiscountsApprove, Permission::DiscountsApply,
                Permission::QuotationsCreate, Permission::QuotationsUpdate,
                Permission::QuotationsApprove, Permission::QuotationsExport,
                Permission::AuditView,
                Permission::EngineeringCalculate, Permission::EngineeringApprove, Permission::EngineeringParams,
            ],
            SystemRole::Gerencia => vec![
                Permission::CatalogView,
                Permission::PricingViewInternal,
                Permission::DiscountsApprove,
                Permission::QuotationsApprove, Permission::QuotationsExport,
                Permission::AuditView,
                Permission::EngineeringApprove,
            ],
            SystemRole::Ingeniero => vec![
                Permission::CatalogView,
                Permission::QuotationsCreate, Permission::QuotationsUpdate, Permission::QuotationsExport,
                Permission::EngineeringCalculate, Permission::EngineeringApprove, Permission::EngineeringParams,
            ],
            SystemRole::Vendedor => vec![
                Permission::CatalogView,
                Permission::DiscountsApply,
                Permission::QuotationsCreate, Permission::QuotationsUpdate, Permission::QuotationsExport,
            ],
        }
    }
}

// ─── Verificación de permisos ─────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserPermission {
    pub user_id: Uuid,
    pub permission: String,
}

/// Verificar si un usuario tiene un permiso específico
/// Los permisos se verifican en backend, nunca solo en frontend.
pub async fn has_permission(pool: &PgPool, user_id: Uuid, permission: &Permission) -> Result<bool> {
    // Check admin role first
    let is_admin = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(
            SELECT 1 FROM user_roles ur
            JOIN roles r ON r.id = ur.role_id
            WHERE ur.user_id = $1 AND r.name = 'Admin'
        )"
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    if is_admin {
        return Ok(true);
    }

    // Check specific permission
    let perm_str = permission.as_str();
    let has = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(
            SELECT 1 FROM user_roles ur
            JOIN role_permissions rp ON rp.role_id = ur.role_id
            JOIN permissions p ON p.id = rp.permission_id
            WHERE ur.user_id = $1 AND p.name = $2
        )"
    )
    .bind(user_id)
    .bind(perm_str)
    .fetch_one(pool)
    .await?;

    Ok(has)
}

/// Exigir un permiso o retornar Forbidden
pub async fn require_permission(pool: &PgPool, user_id: Uuid, permission: &Permission) -> Result<()> {
    if !has_permission(pool, user_id, permission).await? {
        return Err(ReniuError::Forbidden {
            permission: permission.as_str().to_string(),
        });
    }
    Ok(())
}

