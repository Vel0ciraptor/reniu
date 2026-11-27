-- Migration 0002: Company settings and institutional website
-- RENIU Solar Platform

-- ─── Company settings ─────────────────────────────────────────────────────────
CREATE TABLE company_settings (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    key         TEXT NOT NULL UNIQUE,
    value       TEXT,
    value_json  JSONB,
    description TEXT,
    updated_by  UUID REFERENCES users(id) ON DELETE SET NULL,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO company_settings (key, value, description) VALUES
    ('company_name',    'RENIU',                        'Nombre de la empresa'),
    ('phone',           '+591 76382164',                'Teléfono principal'),
    ('email',           'ozabala@reniusrl.com',         'Correo institucional'),
    ('address',         'Calle Monseñor Salvatierra 135', 'Dirección'),
    ('website',         'https://www.reniusrl.com',     'Sitio web'),
    ('whatsapp_number', '+591 76382164',                'Número WhatsApp'),
    ('whatsapp_message','Hola, quisiera recibir información sobre las soluciones solares de RENIU.', 'Mensaje inicial WhatsApp');

-- ─── Website sections (editable content) ─────────────────────────────────────
CREATE TABLE website_sections (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    section_key TEXT NOT NULL UNIQUE,
    title       TEXT,
    subtitle    TEXT,
    content     TEXT,
    content_json JSONB,
    is_visible  BOOLEAN NOT NULL DEFAULT true,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    updated_by  UUID REFERENCES users(id) ON DELETE SET NULL,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─── Services ─────────────────────────────────────────────────────────────────
CREATE TABLE services (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name        TEXT NOT NULL,
    description TEXT,
    icon        TEXT,
    is_active   BOOLEAN NOT NULL DEFAULT true,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO services (name, description, sort_order) VALUES
    ('Ingeniería fotovoltaica',       'Diseño y cálculo de sistemas fotovoltaicos profesionales', 1),
    ('Sistemas On-Grid',              'Sistemas conectados a la red eléctrica', 2),
    ('Sistemas Híbridos',             'Sistemas con almacenamiento y conexión a red', 3),
    ('Sistemas Off-Grid',             'Sistemas autónomos sin conexión a red', 4),
    ('Instalaciones comerciales',     'Soluciones para empresas y negocios', 5),
    ('Instalaciones industriales',    'Soluciones para industrias y grandes consumidores', 6),
    ('Eficiencia energética',         'Auditorías y optimización del consumo energético', 7),
    ('Diseño y ejecución de proyectos','Gestión integral de proyectos solares', 8),
    ('Evaluaciones energéticas',      'Estudio y diagnóstico del consumo energético', 9);

-- ─── Social links ─────────────────────────────────────────────────────────────
CREATE TABLE social_links (
    id       UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    platform TEXT NOT NULL,
    url      TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT true,
    sort_order INTEGER NOT NULL DEFAULT 0
);

-- ─── Projects gallery ─────────────────────────────────────────────────────────
CREATE TABLE projects_gallery (
    id                  UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name                TEXT NOT NULL,
    location            TEXT,
    installation_type   TEXT,
    installed_power_kwp NUMERIC(10,3),
    description         TEXT,
    installation_date   DATE,
    technology_used     TEXT,
    is_published        BOOLEAN NOT NULL DEFAULT false,
    is_featured         BOOLEAN NOT NULL DEFAULT false,
    sort_order          INTEGER NOT NULL DEFAULT 0,
    created_by          UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE gallery_images (
    id         UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    project_id UUID NOT NULL REFERENCES projects_gallery(id) ON DELETE CASCADE,
    file_path  TEXT NOT NULL,
    alt_text   TEXT,
    is_cover   BOOLEAN NOT NULL DEFAULT false,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ─── Contact requests ─────────────────────────────────────────────────────────
CREATE TABLE contact_requests (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    full_name       TEXT NOT NULL,
    phone           TEXT NOT NULL,
    email           TEXT,
    project_type    TEXT,
    message         TEXT NOT NULL,
    privacy_accepted BOOLEAN NOT NULL DEFAULT false,
    ip_address      TEXT,
    is_read         BOOLEAN NOT NULL DEFAULT false,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_contact_requests_created_at ON contact_requests(created_at);
CREATE INDEX idx_contact_requests_is_read    ON contact_requests(is_read);

