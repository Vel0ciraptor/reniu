-- Migration 0007: asignación de permisos base por rol
--
-- La migración 0001 crea roles y permisos, pero no los relaciona.
-- Sin esto, solo el rol Admin funciona (tiene bypass por nombre en código)
-- y Gerencia/Ingeniero/Vendedor reciben 403 en todo.
--
-- Admin se siembra completo por consistencia, aunque el código ya lo deja pasar.

-- ─── Admin: todos los permisos ────────────────────────────────────────────────
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.name = 'Admin'
ON CONFLICT DO NOTHING;

-- ─── Gerencia: revisión, aprobación y consulta ───────────────────────────────
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
JOIN permissions p ON p.name IN (
    'catalog.view',
    'pricing.view_internal',
    'pricing.approve',
    'discounts.create',
    'discounts.approve',
    'quotations.approve',
    'quotations.export',
    'engineering.approve',
    'audit.view'
)
WHERE r.name = 'Gerencia'
ON CONFLICT DO NOTHING;

-- ─── Ingeniero: dimensionamiento y validación técnica ────────────────────────
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
JOIN permissions p ON p.name IN (
    'catalog.view',
    'pricing.view_internal',
    'quotations.create',
    'quotations.update',
    'quotations.export',
    'engineering.calculate',
    'engineering.approve',
    'engineering.params'
)
WHERE r.name = 'Ingeniero'
ON CONFLICT DO NOTHING;

-- ─── Vendedor: cotizaciones y descuentos autorizados ─────────────────────────
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
JOIN permissions p ON p.name IN (
    'catalog.view',
    'discounts.apply',
    'quotations.create',
    'quotations.update',
    'quotations.export'
)
WHERE r.name = 'Vendedor'
ON CONFLICT DO NOTHING;
