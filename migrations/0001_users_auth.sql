-- Migration 0001: Users, roles, permissions, sessions, audit
-- RENIU Solar Platform

-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- ─── Roles ────────────────────────────────────────────────────────────────────
CREATE TABLE roles (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name        TEXT NOT NULL UNIQUE,
    description TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─── Permissions ─────────────────────────────────────────────────────────────
CREATE TABLE permissions (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name        TEXT NOT NULL UNIQUE,
    description TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─── Role → Permissions ───────────────────────────────────────────────────────
CREATE TABLE role_permissions (
    role_id       UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_id UUID NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
    PRIMARY KEY (role_id, permission_id)
);

-- ─── Users ────────────────────────────────────────────────────────────────────
CREATE TABLE users (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    email         TEXT NOT NULL UNIQUE,
    display_name  TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    is_active     BOOLEAN NOT NULL DEFAULT true,
    employee_id   UUID,  -- optional link to employee profile
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_users_email ON users(email);

-- ─── User → Roles ─────────────────────────────────────────────────────────────
CREATE TABLE user_roles (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, role_id)
);

-- ─── Sessions ─────────────────────────────────────────────────────────────────
CREATE TABLE sessions (
    id         UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token      TEXT NOT NULL UNIQUE,
    expires_at TIMESTAMPTZ NOT NULL,
    ip_address TEXT,
    user_agent TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_sessions_token      ON sessions(token);
CREATE INDEX idx_sessions_user_id    ON sessions(user_id);
CREATE INDEX idx_sessions_expires_at ON sessions(expires_at);

-- ─── Audit logs ───────────────────────────────────────────────────────────────
CREATE TABLE audit_logs (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id     UUID REFERENCES users(id) ON DELETE SET NULL,
    action      TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id   UUID,
    old_data    JSONB,
    new_data    JSONB,
    ip_address  TEXT,
    user_agent  TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_audit_logs_user_id    ON audit_logs(user_id);
CREATE INDEX idx_audit_logs_entity     ON audit_logs(entity_type, entity_id);
CREATE INDEX idx_audit_logs_created_at ON audit_logs(created_at);

-- ─── Seed roles ──────────────────────────────────────────────────────────────
INSERT INTO roles (name, description) VALUES
    ('Admin',     'Control total de la plataforma'),
    ('Gerencia',  'Revisión y aprobación de proyectos y cotizaciones'),
    ('Ingeniero', 'Dimensionamiento técnico y validación'),
    ('Vendedor',  'Creación de cotizaciones y gestión de clientes');

-- ─── Seed permissions ─────────────────────────────────────────────────────────
INSERT INTO permissions (name, description) VALUES
    ('employees.create',      'Crear trabajadores'),
    ('employees.update',      'Editar trabajadores'),
    ('employees.publish',     'Publicar perfiles de trabajadores'),
    ('employees.deactivate',  'Desactivar trabajadores'),
    ('catalog.view',          'Ver catálogo de productos'),
    ('catalog.import',        'Importar catálogo desde Excel'),
    ('catalog.update',        'Actualizar productos del catálogo'),
    ('pricing.view_internal', 'Ver precios de adquisición y márgenes'),
    ('pricing.update',        'Modificar precios'),
    ('pricing.approve',       'Aprobar cambios de precio'),
    ('discounts.create',      'Crear descuentos y promociones'),
    ('discounts.approve',     'Aprobar descuentos especiales'),
    ('discounts.apply',       'Aplicar descuentos en cotizaciones'),
    ('quotations.create',     'Crear cotizaciones'),
    ('quotations.update',     'Editar cotizaciones'),
    ('quotations.approve',    'Aprobar cotizaciones'),
    ('quotations.export',     'Exportar cotizaciones y documentos'),
    ('admin.full',            'Acceso completo de administración'),
    ('audit.view',            'Consultar registro de auditoría'),
    ('engineering.calculate', 'Ejecutar dimensionamientos técnicos'),
    ('engineering.approve',   'Aprobar resultados de ingeniería'),
    ('engineering.params',    'Modificar parámetros técnicos');

