// RENIU Solar Platform — Core crate
// Tipos compartidos, errores y utilidades comunes

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Error central de la plataforma
#[derive(Debug, Error)]
pub enum ReniuError {
    #[error("No autenticado")]
    Unauthenticated,

    #[error("Sin permiso: {permission}")]
    Forbidden { permission: String },

    #[error("No encontrado: {resource}")]
    NotFound { resource: String },

    #[error("Conflicto: {message}")]
    Conflict { message: String },

    #[error("Entrada inválida: {message}")]
    Validation { message: String },

    #[error("Error de base de datos: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Error interno: {0}")]
    Internal(#[from] anyhow::Error),
}

pub type Result<T> = std::result::Result<T, ReniuError>;

/// ID único tipado para evitar confundir entidades
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TypedId<T: 'static>(Uuid, std::marker::PhantomData<T>);

impl<T> TypedId<T> {
    pub fn new() -> Self {
        Self(Uuid::new_v4(), std::marker::PhantomData)
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id, std::marker::PhantomData)
    }

    pub fn inner(&self) -> Uuid {
        self.0
    }
}

impl<T> Default for TypedId<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> From<Uuid> for TypedId<T> {
    fn from(id: Uuid) -> Self {
        Self::from_uuid(id)
    }
}

/// Paginación estándar para listados
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination {
    pub page: u32,
    pub per_page: u32,
}

impl Default for Pagination {
    fn default() -> Self {
        Self { page: 1, per_page: 20 }
    }
}

impl Pagination {
    pub fn offset(&self) -> u32 {
        (self.page.saturating_sub(1)) * self.per_page
    }
}

/// Respuesta paginada genérica
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

impl<T> PaginatedResponse<T> {
    pub fn new(items: Vec<T>, total: u64, pagination: &Pagination) -> Self {
        let total_pages = ((total as f64) / (pagination.per_page as f64)).ceil() as u32;
        Self {
            items,
            total,
            page: pagination.page,
            per_page: pagination.per_page,
            total_pages,
        }
    }
}

/// Respuesta API estándar
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self { success: true, data: Some(data), message: None }
    }

    pub fn ok_message(data: T, message: impl Into<String>) -> Self {
        Self { success: true, data: Some(data), message: Some(message.into()) }
    }
}

impl ApiResponse<()> {
    pub fn error(message: impl Into<String>) -> Self {
        Self { success: false, data: None, message: Some(message.into()) }
    }
}

/// Moneda — siempre USD para RENIU
pub const CURRENCY: &str = "USD";

/// Colores institucionales RENIU
pub mod colors {
    pub const BLUE_INSTITUTIONAL: &str = "#0B3C73";
    pub const GREEN_INSTITUTIONAL: &str = "#20A564";
    pub const WHITE: &str = "#FFFFFF";
    pub const GRAY_LIGHT: &str = "#F4F6F8";
    pub const GRAY_BLUE: &str = "#E8EEF4";
    pub const TEXT_PRIMARY: &str = "#17324D";
}

/// Información de contacto de RENIU
pub mod contact {
    pub const PHONE: &str = "+591 76382164";
    pub const EMAIL: &str = "ozabala@reniusrl.com";
    pub const ADDRESS: &str = "Calle Monseñor Salvatierra 135";
    pub const WEBSITE: &str = "https://www.reniusrl.com";
}

