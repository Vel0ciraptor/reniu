-- Migration 0006: Solar calculations, labor, pricing, discounts, quotations
-- RENIU Solar Platform

-- ─── Solar resource data ──────────────────────────────────────────────────────
CREATE TABLE solar_resource_data (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    department      TEXT NOT NULL,
    municipality    TEXT NOT NULL,
    latitude        NUMERIC(10,7),
    longitude       NUMERIC(10,7),
    -- HSP por mes (kWh/m²/día)
    hsp_jan         NUMERIC(5,3),
    hsp_feb         NUMERIC(5,3),
    hsp_mar         NUMERIC(5,3),
    hsp_apr         NUMERIC(5,3),
    hsp_may         NUMERIC(5,3),
    hsp_jun         NUMERIC(5,3),
    hsp_jul         NUMERIC(5,3),
    hsp_aug         NUMERIC(5,3),
    hsp_sep         NUMERIC(5,3),
    hsp_oct         NUMERIC(5,3),
    hsp_nov         NUMERIC(5,3),
    hsp_dec         NUMERIC(5,3),
    hsp_annual_avg  NUMERIC(5,3),
    design_month    INTEGER CHECK (design_month BETWEEN 1 AND 12),
    data_source     TEXT,
    validated_by    UUID REFERENCES users(id) ON DELETE SET NULL,
    validation_date DATE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (department, municipality)
);

-- ─── Solar calculations ───────────────────────────────────────────────────────
CREATE TABLE solar_calculations (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    project_id      UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    system_type     TEXT NOT NULL CHECK (system_type IN ('on_grid','hybrid','off_grid')),
    version         INTEGER NOT NULL DEFAULT 1,
    -- Inputs
    input_data      JSONB NOT NULL,
    -- Results
    result_data     JSONB NOT NULL,
    -- Engine metadata
    engine_version  TEXT NOT NULL DEFAULT '1.0.0',
    -- Validation
    validation_status TEXT NOT NULL DEFAULT 'pending' CHECK (validation_status IN ('pending','approved','rejected','needs_review')),
    validated_by    UUID REFERENCES users(id) ON DELETE SET NULL,
    validated_at    TIMESTAMPTZ,
    validation_notes TEXT,
    -- Metadatos
    calculated_by   UUID REFERENCES users(id) ON DELETE SET NULL,
    calculated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_solar_calculations_project ON solar_calculations(project_id);

-- ─── Labor rates ──────────────────────────────────────────────────────────────
CREATE TABLE surface_types (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name            TEXT NOT NULL UNIQUE,
    description     TEXT,
    base_rate_usd_m2 NUMERIC(10,4) NOT NULL,
    is_active       BOOLEAN NOT NULL DEFAULT true,
    sort_order      INTEGER NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO surface_types (name, description, base_rate_usd_m2) VALUES
    ('Calamina',              'Techo de calamina metálica', 0),
    ('Teja',                  'Techo de teja cerámica o colonial', 0),
    ('Losa de hormigón',      'Losa de concreto plana', 0),
    ('Cubierta metálica',     'Cubierta metálica industrializada', 0),
    ('Estructura elevada',    'Estructura sobre columnas o pórticos', 0),
    ('Piso o terreno',        'Instalación a nivel de suelo', 0),
    ('Marquesina',            'Marquesina o cochera solar', 0),
    ('Superficie especial',   'Superficie no estándar con requerimientos especiales', 0);

-- NOTA: Las tarifas reales serán ingresadas por RENIU desde el panel administrativo

CREATE TABLE labor_adjustments (
    id               UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    project_id       UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    surface_type_id  UUID REFERENCES surface_types(id) ON DELETE SET NULL,
    standard_rate    NUMERIC(10,4) NOT NULL,
    custom_rate      NUMERIC(10,4),
    difficulty_factor NUMERIC(5,3) DEFAULT 1.0,
    surcharges_json  JSONB,
    reason           TEXT,
    adjusted_by      UUID REFERENCES users(id) ON DELETE SET NULL,
    adjusted_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─── Discounts ────────────────────────────────────────────────────────────────
CREATE TABLE discounts (
    id                  UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name                TEXT NOT NULL,
    description         TEXT,
    discount_type       TEXT NOT NULL CHECK (discount_type IN ('percentage','fixed','category','product','labor','project','volume','special')),
    value               NUMERIC(10,4) NOT NULL,
    currency            TEXT DEFAULT 'USD',
    -- Vigencia
    starts_at           TIMESTAMPTZ,
    ends_at             TIMESTAMPTZ,
    is_active           BOOLEAN NOT NULL DEFAULT true,
    -- Condiciones
    applicable_categories JSONB,
    applicable_products   JSONB,
    applicable_system_types JSONB,
    client_type         TEXT,
    minimum_amount_usd  NUMERIC(14,4),
    minimum_quantity    INTEGER,
    -- Autorización
    authorization_level TEXT NOT NULL DEFAULT 'automatic' CHECK (authorization_level IN ('automatic','authorized','special')),
    max_discount_pct    NUMERIC(5,2),
    max_discount_usd    NUMERIC(14,4),
    -- Metadatos
    priority            INTEGER NOT NULL DEFAULT 0,
    created_by          UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_discounts_active ON discounts(is_active);

-- ─── Quotations ───────────────────────────────────────────────────────────────
CREATE TABLE quotations (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    project_id      UUID NOT NULL REFERENCES projects(id) ON DELETE RESTRICT,
    quote_number    TEXT NOT NULL UNIQUE,
    version         INTEGER NOT NULL DEFAULT 1,
    status          TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','pending_review','approved','rejected','expired')),
    -- Snapshot de precios al momento de cotizar
    items_snapshot  JSONB NOT NULL DEFAULT '[]',
    discounts_snapshot JSONB NOT NULL DEFAULT '[]',
    -- Totales
    subtotal_usd    NUMERIC(14,4) NOT NULL DEFAULT 0,
    discount_total_usd NUMERIC(14,4) NOT NULL DEFAULT 0,
    total_usd       NUMERIC(14,4) NOT NULL DEFAULT 0,
    -- Validez
    valid_until     DATE,
    -- Metadatos
    notes           TEXT,
    created_by      UUID REFERENCES users(id) ON DELETE SET NULL,
    approved_by     UUID REFERENCES users(id) ON DELETE SET NULL,
    approved_at     TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_quotations_project ON quotations(project_id);
CREATE INDEX idx_quotations_status  ON quotations(status);

CREATE TABLE quotation_items (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    quotation_id    UUID NOT NULL REFERENCES quotations(id) ON DELETE CASCADE,
    product_id      UUID REFERENCES products(id) ON DELETE SET NULL,
    -- Snapshot del producto al momento de cotizar
    sku             TEXT,
    name            TEXT NOT NULL,
    description     TEXT,
    unit            TEXT NOT NULL DEFAULT 'ud',
    quantity        NUMERIC(10,3) NOT NULL,
    unit_price_usd  NUMERIC(14,4) NOT NULL,
    discount_pct    NUMERIC(5,2) NOT NULL DEFAULT 0,
    subtotal_usd    NUMERIC(14,4) NOT NULL,
    -- Separación interna (nunca visible para vendedores)
    cost_price_usd  NUMERIC(14,4),  -- precio de adquisición (oculto para vendedores)
    sort_order      INTEGER NOT NULL DEFAULT 0
);

-- ─── Generated documents ──────────────────────────────────────────────────────
CREATE TABLE generated_documents (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    quotation_id  UUID NOT NULL REFERENCES quotations(id) ON DELETE CASCADE,
    doc_type      TEXT NOT NULL CHECK (doc_type IN ('commercial_proposal','technical_report','budget','full_report')),
    file_path     TEXT NOT NULL,
    file_size     BIGINT,
    generated_by  UUID REFERENCES users(id) ON DELETE SET NULL,
    generated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─── Electricity tariffs (for financial analysis) ─────────────────────────────
CREATE TABLE electricity_tariffs (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    distributor     TEXT NOT NULL,
    department      TEXT NOT NULL,
    tariff_category TEXT NOT NULL,
    consumer_type   TEXT,
    rate_usd_kwh    NUMERIC(10,6) NOT NULL,
    valid_from      DATE NOT NULL,
    valid_until     DATE,
    is_active       BOOLEAN NOT NULL DEFAULT true,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

