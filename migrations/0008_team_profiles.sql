-- Migration 0008: perfiles publicados del equipo directivo
--
-- Fuente de datos de `/api/public/team` y de las tarjetas digitales
-- `/personal/:nombre`. Es idempotente: si el slug ya existe no se sobrescribe,
-- de modo que los cambios hechos desde el panel de administración se respetan.
--
-- Los teléfonos y correos son los datos corporativos entregados por RENIU.

INSERT INTO employees (
    full_name,
    job_title,
    department_id,
    bio,
    phone,
    whatsapp,
    email,
    website_url,
    location,
    slug,
    status,
    phone_public,
    email_public,
    whatsapp_public,
    linkedin_public,
    is_featured,
    sort_order
) VALUES
    (
        'Oscar Zabala',
        'Gerente General',
        (SELECT id FROM departments WHERE name = 'Gerencia General'),
        'Estrategia, ingeniería y proyectos llave en mano.',
        '+59176382164',
        '+59176382164',
        'ozabala@reniusrl.com',
        'https://www.reniusrl.com',
        'Monseñor Salvatierra 135, Santa Cruz',
        'oscar-zabala',
        'published',
        TRUE,
        TRUE,
        TRUE,
        FALSE,
        TRUE,
        1
    ),
    (
        'Marcos Lopes',
        'Ing. de Producción',
        (SELECT id FROM departments WHERE name = 'Operaciones'),
        'Producción, montaje y control de calidad en obra.',
        '+59171800988',
        '+59171800988',
        'mlopes@reniusrl.com',
        'https://www.reniusrl.com',
        'Monseñor Salvatierra 135, Santa Cruz',
        'marcos-lopes',
        'published',
        TRUE,
        TRUE,
        TRUE,
        FALSE,
        FALSE,
        2
    ),
    (
        'Mario Sandi',
        'Gerente Automatización',
        (SELECT id FROM departments WHERE name = 'Ingeniería'),
        'Automatización industrial, tableros y telemetría.',
        '+59175555565',
        '+59175555565',
        'msandi@reniusrl.com',
        'https://www.reniusrl.com',
        'Monseñor Salvatierra 135, Santa Cruz',
        'mario-sandi',
        'published',
        TRUE,
        TRUE,
        TRUE,
        FALSE,
        FALSE,
        3
    ),
    (
        'Rodrigo Rueda',
        'Gerente Solar',
        (SELECT id FROM departments WHERE name = 'Ingeniería'),
        'Sistemas fotovoltaicos, bombeo solar y electromovilidad.',
        '+59173187833',
        '+59173187833',
        'rrueda@reniusrl.com',
        'https://www.reniusrl.com',
        'Monseñor Salvatierra 135, Santa Cruz',
        'rodrigo-rueda',
        'published',
        TRUE,
        TRUE,
        TRUE,
        FALSE,
        FALSE,
        4
    )
ON CONFLICT (slug) DO NOTHING;
