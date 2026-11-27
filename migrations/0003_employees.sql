-- Migration 0003: Employees and digital profiles
-- RENIU Solar Platform

-- ─── Departments ──────────────────────────────────────────────────────────────
CREATE TABLE departments (
    id         UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name       TEXT NOT NULL UNIQUE,
    sort_order INTEGER NOT NULL DEFAULT 0
);

INSERT INTO departments (name, sort_order) VALUES
    ('Gerencia General', 1),
    ('Ingeniería', 2),
    ('Ventas', 3),
    ('Administración', 4),
    ('Operaciones', 5);

-- ─── Employees ────────────────────────────────────────────────────────────────
-- Separado de la tabla users (un trabajador puede no tener cuenta de acceso)
CREATE TABLE employees (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    full_name       TEXT NOT NULL,
    job_title       TEXT NOT NULL,
    department_id   UUID REFERENCES departments(id) ON DELETE SET NULL,
    bio             TEXT,
    photo_path      TEXT,
    phone           TEXT,
    whatsapp        TEXT,
    email           TEXT,
    linkedin_url    TEXT,
    website_url     TEXT,
    location        TEXT,
    slug            TEXT NOT NULL UNIQUE,
    status          TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','published','hidden','deactivated')),
    -- Visibilidad de campos en perfil público
    phone_public    BOOLEAN NOT NULL DEFAULT false,
    email_public    BOOLEAN NOT NULL DEFAULT true,
    whatsapp_public BOOLEAN NOT NULL DEFAULT false,
    linkedin_public BOOLEAN NOT NULL DEFAULT true,
    -- Metadatos
    sort_order      INTEGER NOT NULL DEFAULT 0,
    is_featured     BOOLEAN NOT NULL DEFAULT false,
    created_by      UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_employees_slug   ON employees(slug);
CREATE INDEX idx_employees_status ON employees(status);

-- ─── Employee specialties ─────────────────────────────────────────────────────
CREATE TABLE employee_specialties (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    sort_order  INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX idx_employee_specialties_employee ON employee_specialties(employee_id);

-- ─── Employee QR codes ────────────────────────────────────────────────────────
CREATE TABLE employee_qr_codes (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    png_path    TEXT,
    svg_path    TEXT,
    target_url  TEXT NOT NULL,
    generated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_employee_qr_codes_employee ON employee_qr_codes(employee_id);

