-- Migration 0005: Clients, projects and energy data
-- RENIU Solar Platform

-- ─── Clients ──────────────────────────────────────────────────────────────────
CREATE TABLE clients (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    full_name     TEXT NOT NULL,
    tax_id        TEXT,  -- NIT o documento
    phone         TEXT,
    email         TEXT,
    address       TEXT,
    client_type   TEXT DEFAULT 'residential' CHECK (client_type IN ('residential','commercial','industrial')),
    notes         TEXT,
    created_by    UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_clients_full_name ON clients(full_name);
CREATE INDEX idx_clients_tax_id    ON clients(tax_id);

-- ─── Projects ─────────────────────────────────────────────────────────────────
CREATE TABLE projects (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    client_id       UUID NOT NULL REFERENCES clients(id) ON DELETE RESTRICT,
    name            TEXT NOT NULL,
    system_type     TEXT CHECK (system_type IN ('on_grid','hybrid','off_grid')),
    status          TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active','quoted','approved','installed','cancelled')),
    -- Ubicación
    department      TEXT,
    municipality    TEXT,
    address         TEXT,
    latitude        NUMERIC(10,7),
    longitude       NUMERIC(10,7),
    -- Instalación
    property_type   TEXT,
    connection_type TEXT,
    phase_type      TEXT CHECK (phase_type IN ('single','three')),
    voltage         NUMERIC(6,1),
    available_area_m2 NUMERIC(10,2),
    -- Metadatos
    notes           TEXT,
    assigned_to     UUID REFERENCES users(id) ON DELETE SET NULL,
    created_by      UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_projects_client ON projects(client_id);
CREATE INDEX idx_projects_status ON projects(status);

CREATE TABLE project_photos (
    id         UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    file_path  TEXT NOT NULL,
    description TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─── Energy bills ─────────────────────────────────────────────────────────────
CREATE TABLE energy_bills (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    project_id      UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    bill_month      INTEGER NOT NULL CHECK (bill_month BETWEEN 1 AND 12),
    bill_year       INTEGER NOT NULL,
    distributor     TEXT,
    tariff_category TEXT,
    consumption_kwh NUMERIC(10,3) NOT NULL,
    amount_usd      NUMERIC(10,4),
    max_demand_kw   NUMERIC(10,3),
    file_path       TEXT,  -- foto o PDF de la factura
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_energy_bills_project ON energy_bills(project_id);

-- ─── Electrical loads (cuadro de cargas) ─────────────────────────────────────
CREATE TABLE electrical_loads (
    id                  UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    project_id          UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    equipment_name      TEXT NOT NULL,
    quantity            INTEGER NOT NULL DEFAULT 1,
    power_w             NUMERIC(10,2) NOT NULL,
    power_unit          TEXT NOT NULL DEFAULT 'W',
    daily_hours         NUMERIC(5,2) NOT NULL,
    days_per_month      INTEGER NOT NULL DEFAULT 30,
    power_factor        NUMERIC(4,3) DEFAULT 0.9,
    simultaneity        NUMERIC(4,3) DEFAULT 1.0,
    current_type        TEXT NOT NULL DEFAULT 'AC' CHECK (current_type IN ('AC','DC')),
    priority            TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('critical','high','normal','low')),
    startup_power_w     NUMERIC(10,2),
    -- Calculados
    daily_consumption_kwh  NUMERIC(10,4),
    monthly_consumption_kwh NUMERIC(10,4),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_electrical_loads_project ON electrical_loads(project_id);

-- ─── Installation surfaces ────────────────────────────────────────────────────
CREATE TABLE installation_surfaces (
    id                      UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    project_id              UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    surface_type            TEXT NOT NULL,
    total_area_m2           NUMERIC(10,2),
    panel_area_m2           NUMERIC(10,2),
    effective_area_m2       NUMERIC(10,2),
    billable_labor_area_m2  NUMERIC(10,2),
    tilt_degrees            NUMERIC(5,2),
    azimuth_degrees         NUMERIC(5,2),
    height_m                NUMERIC(6,2),
    access_difficulty       TEXT DEFAULT 'normal',
    structure_type          TEXT,
    notes                   TEXT,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

