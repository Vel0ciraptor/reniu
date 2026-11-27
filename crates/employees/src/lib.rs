// RENIU Solar Platform — Employees crate
// CRUD de trabajadores y perfiles digitales

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;
use reniu_core::{Result, ReniuError};

pub mod vcf;
pub mod qr;

// ─── Modelos ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Employee {
    pub id: Uuid,
    pub full_name: String,
    pub job_title: String,
    pub department_id: Option<Uuid>,
    pub bio: Option<String>,
    pub photo_path: Option<String>,
    pub phone: Option<String>,
    pub whatsapp: Option<String>,
    pub email: Option<String>,
    pub linkedin_url: Option<String>,
    pub website_url: Option<String>,
    pub location: Option<String>,
    pub slug: String,
    pub status: String,
    // Visibilidad
    pub phone_public: bool,
    pub email_public: bool,
    pub whatsapp_public: bool,
    pub linkedin_public: bool,
    // Metadatos
    pub sort_order: i32,
    pub is_featured: bool,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/// Perfil público — solo campos autorizados para mostrar en la web
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmployeePublicProfile {
    pub full_name: String,
    pub job_title: String,
    pub department: Option<String>,
    pub bio: Option<String>,
    pub photo_url: Option<String>,
    pub phone: Option<String>,       // solo si phone_public
    pub whatsapp: Option<String>,    // solo si whatsapp_public
    pub email: Option<String>,       // solo si email_public
    pub linkedin_url: Option<String>, // solo si linkedin_public
    pub website_url: Option<String>,
    pub location: Option<String>,
    pub slug: String,
    pub specialties: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEmployee {
    pub full_name: String,
    pub job_title: String,
    pub department_id: Option<Uuid>,
    pub bio: Option<String>,
    pub phone: Option<String>,
    pub whatsapp: Option<String>,
    pub email: Option<String>,
    pub linkedin_url: Option<String>,
    pub website_url: Option<String>,
    pub location: Option<String>,
    pub slug: String,
    pub status: String,
    pub phone_public: bool,
    pub email_public: bool,
    pub whatsapp_public: bool,
    pub linkedin_public: bool,
    pub is_featured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEmployee {
    pub full_name: Option<String>,
    pub job_title: Option<String>,
    pub department_id: Option<Uuid>,
    pub bio: Option<String>,
    pub phone: Option<String>,
    pub whatsapp: Option<String>,
    pub email: Option<String>,
    pub linkedin_url: Option<String>,
    pub website_url: Option<String>,
    pub location: Option<String>,
    pub slug: Option<String>,
    pub status: Option<String>,
    pub phone_public: Option<bool>,
    pub email_public: Option<bool>,
    pub whatsapp_public: Option<bool>,
    pub linkedin_public: Option<bool>,
    pub is_featured: Option<bool>,
}

// ─── CRUD ─────────────────────────────────────────────────────────────────────

pub async fn create_employee(pool: &PgPool, data: &CreateEmployee, created_by: Uuid) -> Result<Employee> {
    // Validar slug único
    let slug_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM employees WHERE slug = $1)"
    )
    .bind(&data.slug)
    .fetch_one(pool)
    .await?;

    if slug_exists {
        return Err(ReniuError::Conflict {
            message: format!("El slug '{}' ya está en uso.", data.slug),
        });
    }

    let employee = sqlx::query_as::<_, Employee>(
        "INSERT INTO employees (
            full_name, job_title, department_id, bio, phone, whatsapp, email,
            linkedin_url, website_url, location, slug, status,
            phone_public, email_public, whatsapp_public, linkedin_public,
            is_featured, created_by
        ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)
        RETURNING *"
    )
    .bind(&data.full_name)
    .bind(&data.job_title)
    .bind(data.department_id)
    .bind(&data.bio)
    .bind(&data.phone)
    .bind(&data.whatsapp)
    .bind(&data.email)
    .bind(&data.linkedin_url)
    .bind(&data.website_url)
    .bind(&data.location)
    .bind(&data.slug)
    .bind(&data.status)
    .bind(data.phone_public)
    .bind(data.email_public)
    .bind(data.whatsapp_public)
    .bind(data.linkedin_public)
    .bind(data.is_featured)
    .bind(created_by)
    .fetch_one(pool)
    .await?;

    Ok(employee)
}

pub async fn get_employee_by_slug(pool: &PgPool, slug: &str) -> Result<Employee> {
    sqlx::query_as::<_, Employee>("SELECT * FROM employees WHERE slug = $1")
        .bind(slug)
        .fetch_optional(pool)
        .await?
        .ok_or(ReniuError::NotFound { resource: format!("employee/{slug}") })
}

pub async fn get_employee_public_profile(pool: &PgPool, slug: &str) -> Result<EmployeePublicProfile> {
    let emp = sqlx::query_as::<_, Employee>(
        "SELECT * FROM employees WHERE slug = $1 AND status = 'published'"
    )
    .bind(slug)
    .fetch_optional(pool)
    .await?
    .ok_or(ReniuError::NotFound { resource: format!("employee/{slug}") })?;

    // Cargar departamento
    let department = if let Some(dept_id) = emp.department_id {
        sqlx::query_scalar::<_, String>("SELECT name FROM departments WHERE id = $1")
            .bind(dept_id)
            .fetch_optional(pool)
            .await?
    } else {
        None
    };

    // Cargar especialidades
    let specialties = sqlx::query_scalar::<_, String>(
        "SELECT name FROM employee_specialties WHERE employee_id = $1 ORDER BY sort_order"
    )
    .bind(emp.id)
    .fetch_all(pool)
    .await?;

    Ok(EmployeePublicProfile {
        full_name: emp.full_name,
        job_title: emp.job_title,
        department,
        bio: emp.bio,
        photo_url: emp.photo_path,
        phone: if emp.phone_public { emp.phone } else { None },
        whatsapp: if emp.whatsapp_public { emp.whatsapp } else { None },
        email: if emp.email_public { emp.email } else { None },
        linkedin_url: if emp.linkedin_public { emp.linkedin_url } else { None },
        website_url: emp.website_url,
        location: emp.location,
        slug: emp.slug,
        specialties,
    })
}

pub async fn list_published_employees(pool: &PgPool) -> Result<Vec<EmployeePublicProfile>> {
    let employees = sqlx::query_as::<_, Employee>(
        "SELECT * FROM employees WHERE status = 'published' ORDER BY is_featured DESC, sort_order ASC, full_name ASC"
    )
    .fetch_all(pool)
    .await?;

    let mut profiles = Vec::with_capacity(employees.len());
    for emp in employees {
        let slug = emp.slug.clone();
        let profile = EmployeePublicProfile {
            full_name: emp.full_name,
            job_title: emp.job_title,
            department: None, // simplified for listing
            bio: None,
            photo_url: emp.photo_path,
            phone: if emp.phone_public { emp.phone } else { None },
            whatsapp: if emp.whatsapp_public { emp.whatsapp } else { None },
            email: if emp.email_public { emp.email } else { None },
            linkedin_url: None,
            website_url: None,
            location: emp.location,
            slug,
            specialties: vec![],
        };
        profiles.push(profile);
    }
    Ok(profiles)
}

pub async fn publish_employee(pool: &PgPool, id: Uuid) -> Result<()> {
    let rows = sqlx::query(
        "UPDATE employees SET status = 'published', updated_at = NOW() WHERE id = $1"
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();

    if rows == 0 {
        return Err(ReniuError::NotFound { resource: format!("employee/{id}") });
    }
    Ok(())
}

pub async fn deactivate_employee(pool: &PgPool, id: Uuid) -> Result<()> {
    sqlx::query(
        "UPDATE employees SET status = 'deactivated', updated_at = NOW() WHERE id = $1"
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

