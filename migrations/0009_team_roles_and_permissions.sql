-- Migration 0007: Seed role_permissions and quote_history table
-- RENIU Solar Platform

-- ─── Seed role_permissions ───────────────────────────────────────────────────
-- Admin: todos los permisos
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.name = 'Admin'
ON CONFLICT DO NOTHING;

-- Gerencia
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
JOIN permissions p ON p.name IN (
    'catalog.view',
    'pricing.view_internal',
    'discounts.approve',
    'quotations.approve',
    'quotations.export',
    'audit.view',
    'engineering.approve'
)
WHERE r.name = 'Gerencia'
ON CONFLICT DO NOTHING;

-- Ingeniero
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
JOIN permissions p ON p.name IN (
    'catalog.view',
    'quotations.create',
    'quotations.update',
    'quotations.export',
    'engineering.calculate',
    'engineering.approve',
    'engineering.params'
)
WHERE r.name = 'Ingeniero'
ON CONFLICT DO NOTHING;

-- Vendedor (ej. Marcos Lopes): solo cotizador, historial y propuestas (sin costos internos ni admin)
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
JOIN permissions p ON p.name IN (
    'catalog.view',
    'discounts.apply',
    'quotations.create',
    'quotations.update',
    'quotations.export',
    'engineering.calculate'
)
WHERE r.name = 'Vendedor'
ON CONFLICT DO NOTHING;

-- ─── Historial de cotizaciones del cotizador técnico-comercial ────────────────
CREATE TABLE IF NOT EXISTS quote_history (
    id               UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    quote_code       TEXT NOT NULL,
    client_name      TEXT NOT NULL,
    project_name     TEXT NOT NULL,
    department       TEXT NOT NULL,
    municipality     TEXT NOT NULL,
    system_type      TEXT NOT NULL,
    usd_bob          NUMERIC(10,4) NOT NULL,
    summary_json     JSONB NOT NULL,
    comparisons_json JSONB NOT NULL,
    created_by       UUID REFERENCES users(id) ON DELETE SET NULL,
    created_by_name  TEXT NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_quote_history_created_at ON quote_history(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_quote_history_created_by ON quote_history(created_by);
