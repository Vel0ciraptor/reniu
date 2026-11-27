-- Migration 0004: Product catalog
-- RENIU Solar Platform

-- ─── Suppliers ────────────────────────────────────────────────────────────────
CREATE TABLE suppliers (
    id         UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name       TEXT NOT NULL,
    country    TEXT,
    contact    TEXT,
    notes      TEXT,
    is_active  BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─── Product categories ───────────────────────────────────────────────────────
CREATE TABLE product_categories (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name        TEXT NOT NULL UNIQUE,
    description TEXT,
    sort_order  INTEGER NOT NULL DEFAULT 0
);

INSERT INTO product_categories (name, sort_order) VALUES
    ('Paneles solares', 1),
    ('Inversores', 2),
    ('Baterías', 3),
    ('Controladores MPPT', 4),
    ('Protecciones', 5),
    ('Estructuras', 6),
    ('Cableado', 7),
    ('Accesorios', 8),
    ('Materiales eléctricos', 9),
    ('Mano de obra', 10),
    ('Servicios', 11),
    ('Costos adicionales', 12);

-- ─── Products ─────────────────────────────────────────────────────────────────
CREATE TABLE products (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    sku             TEXT UNIQUE,
    name            TEXT NOT NULL,
    brand           TEXT,
    model           TEXT,
    category_id     UUID REFERENCES product_categories(id) ON DELETE SET NULL,
    supplier_id     UUID REFERENCES suppliers(id) ON DELETE SET NULL,
    description     TEXT,
    unit            TEXT NOT NULL DEFAULT 'ud',
    -- Precios (siempre NUMERIC para dinero, nunca FLOAT)
    cost_price      NUMERIC(14,4),  -- precio de adquisición (interno)
    sale_price      NUMERIC(14,4),  -- precio de venta
    currency        TEXT NOT NULL DEFAULT 'USD',
    -- Especificaciones técnicas en JSON (flexible por categoría)
    specifications  JSONB,
    -- Archivos
    photo_path      TEXT,
    datasheet_path  TEXT,
    -- Estado
    is_active       BOOLEAN NOT NULL DEFAULT true,
    is_discontinued BOOLEAN NOT NULL DEFAULT false,
    -- Versión de catálogo
    catalog_version_id UUID,  -- se llenará con FK después
    -- Metadatos
    created_by      UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_products_sku      ON products(sku);
CREATE INDEX idx_products_category ON products(category_id);
CREATE INDEX idx_products_active   ON products(is_active);

-- ─── Product price history ────────────────────────────────────────────────────
CREATE TABLE product_price_history (
    id             UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    product_id     UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    old_cost_price NUMERIC(14,4),
    new_cost_price NUMERIC(14,4),
    old_sale_price NUMERIC(14,4),
    new_sale_price NUMERIC(14,4),
    change_source  TEXT,  -- 'excel_import', 'manual', 'admin'
    catalog_version_id UUID,
    changed_by     UUID REFERENCES users(id) ON DELETE SET NULL,
    changed_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    notes          TEXT
);

CREATE INDEX idx_price_history_product ON product_price_history(product_id);
CREATE INDEX idx_price_history_date    ON product_price_history(changed_at);

-- ─── Catalog versions ─────────────────────────────────────────────────────────
CREATE TABLE catalog_versions (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    version     TEXT NOT NULL,
    description TEXT,
    is_active   BOOLEAN NOT NULL DEFAULT false,
    created_by  UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─── Excel imports ────────────────────────────────────────────────────────────
CREATE TABLE excel_imports (
    id               UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    file_name        TEXT NOT NULL,
    file_path        TEXT NOT NULL,
    file_size        BIGINT,
    catalog_version_id UUID REFERENCES catalog_versions(id) ON DELETE SET NULL,
    status           TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','processing','preview','completed','failed')),
    total_rows       INTEGER,
    new_rows         INTEGER,
    updated_rows     INTEGER,
    rejected_rows    INTEGER,
    errors_json      JSONB,
    imported_by      UUID REFERENCES users(id) ON DELETE SET NULL,
    started_at       TIMESTAMPTZ,
    completed_at     TIMESTAMPTZ,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE excel_column_mappings (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    import_id       UUID NOT NULL REFERENCES excel_imports(id) ON DELETE CASCADE,
    sheet_name      TEXT NOT NULL,
    excel_column    TEXT NOT NULL,
    internal_field  TEXT NOT NULL
);

