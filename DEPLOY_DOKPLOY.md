# Despliegue en Dokploy

## 1. Corregir la rama

Dokploy intenta clonar `master` por defecto, pero el repositorio usa `main`.

En Dokploy:

1. Abre la Application.
2. Ve a **Source / General**.
3. Cambia **Branch** de `master` a `main`.
4. Guarda y redespliega.

El error `fatal: Remote branch master not found in upstream origin` desaparece con ese cambio.

## 2. Variables de entorno

Configura en Dokploy (**Environment**):

```env
DATABASE_URL=postgresql://reniu:TU_PASSWORD@postgres:5432/reniu_platform
POSTGRES_PASSWORD=TU_PASSWORD
BASE_URL=https://www.reniusrl.com
ALLOWED_ORIGIN=https://www.reniusrl.com
WEB_ADDR=0.0.0.0:3000
STORAGE_PATH=/app/storage
COOKIE_SECURE=true
ADMIN_EMAIL=ozabala@reniusrl.com
ADMIN_PASSWORD=UNA_CONTRASENA_DE_MINIMO_8_CARACTERES
ADMIN_DISPLAY_NAME=Administrador RENIU
RUST_LOG=reniu_web=info,reniu_api=info,tower_http=info
```

### Cuentas del equipo y recuperación de contraseña

```env
# Cuentas que se crean solas si no existen (idempotente)
OSCAR_PASSWORD=...
MARIO_PASSWORD=...
RODRIGO_PASSWORD=...
MARCOS_PASSWORD=...

# Lista blanca: solo estos correos pueden pedir restablecimiento
TEAM_EMAILS=ozabala@reniusrl.com,msandi@reniusrl.com,rrueda@reniusrl.com,mlopes@reniusrl.com

# SMTP para enviar el enlace de restablecimiento (Hostinger)
SMTP_HOST=smtp.hostinger.com
SMTP_PORT=465
SMTP_TLS=ssl
SMTP_USERNAME=no-reply@reniusrl.com
SMTP_PASSWORD=CONTRASENA_DEL_BUZON
SMTP_FROM=no-reply@reniusrl.com
SMTP_FROM_NAME=RENIU S.R.L.
```

Si `SMTP_USERNAME`/`SMTP_PASSWORD` no están configurados, el sistema **no envía correo** pero
escribe el enlace de restablecimiento en los logs (`RUST_LOG=reniu_web=info`). Así un
administrador puede desbloquear el acceso sin depender del correo.

Notas:

- `POSTGRES_PASSWORD` es obligatoria para que PostgreSQL y la app usen la misma contraseña.
- Si la contraseña contiene `@`, `:`, `/` o `#`, usa una contraseña alfanumérica o codifícala en `DATABASE_URL`.
- `COOKIE_SECURE=true` requiere HTTPS. Para pruebas por HTTP usa `false`.

## 3. Opción A — Application con Dockerfile (recomendada)

1. En Dokploy crea una **Application**.
2. Source: GitHub `Vel0ciraptor/reniu`, branch `main`.
3. Build: **Dockerfile**.
4. Dockerfile path: `Dockerfile`.
5. Container Port: `3000`.
6. Añade las variables de entorno del punto 2.
7. Crea una base de datos PostgreSQL en Dokploy y usa su URL interna como `DATABASE_URL`.
8. Asigna el dominio al puerto `3000` con HTTPS (Let's Encrypt).
9. Despliega.

El contenedor sirve:

- `/` y todas las páginas públicas.
- `/app/login` y `/app/logout`.
- `/app/recuperar` (enlace de restablecimiento por correo).
- `/contacto` (formulario).
- `/api/*` (API embebida).
- `/health`.

## 4. Opción B — Docker Compose

1. Crea una aplicación **Docker Compose** en Dokploy.
2. Compose path: `docker-compose.yml`.
3. Configura `POSTGRES_PASSWORD` (y el resto de variables) en **Environment**.
4. Asigna el dominio al servicio `web`, puerto `3000`.
5. Despliega.

El compose levanta `postgres` + `web`. No hay servicio `api` separado porque el API va embebido en `web`.

## 5. Verificación

- `https://TU_DOMINIO/` → web institucional.
- `https://TU_DOMINIO/app/login` → formulario de acceso.
- `https://TU_DOMINIO/health` → `{"status":"ok",...}`.
- `https://TU_DOMINIO/contacto` → enviar una solicitud de prueba.
- Login con `ADMIN_EMAIL` / `ADMIN_PASSWORD`.

## 5.1 Puerto correcto: 3000, no 3021

El puerto del dominio en Dokploy es el **puerto interno del contenedor**, no un
puerto del host. El contenedor escucha en `3000` (`EXPOSE 3000` y
`WEB_ADDR=0.0.0.0:3000`).

- Que Dokploy use el puerto `3000` en el host para su propio panel **no genera
  conflicto**: cada contenedor tiene su propia red. Traefik llega al contenedor
  por la red interna de Docker, no por `localhost:3000` del host.
- En **Domains**, configura el dominio con **Container Port = 3000** y HTTPS.
- No publiques puertos al host (`3021:3000`) salvo que quieras probar sin
  dominio. Publicar puertos no es necesario para que Traefik enrute.
- Si de verdad necesitas otro puerto interno, cambia también la variable
  `WEB_ADDR=0.0.0.0:3021` y usa `3021` como Container Port. De lo contrario,
  Traefik apunta a un puerto donde nadie escucha y la respuesta falla.

Diagnóstico rápido en el servidor:

```bash
# ¿El contenedor está arriba y en qué puerto?
docker ps --format '{{.Names}}\t{{.Ports}}'

# ¿La app responde dentro del contenedor?
docker exec -it <nombre_contenedor> curl -i http://127.0.0.1:3000/health

# ¿Traefik tiene el router del dominio?
docker logs --tail 80 $(docker ps -qf name=traefik)
```

Si el `curl` interno devuelve `200`, la app está bien y el problema es solo el
puerto/dominio en Dokploy. Un `404 page not found` de Traefik significa que
ningún router coincide con ese dominio: revisa que el dominio esté guardado en
la app correcta, que el DNS apunte al servidor y que el Container Port sea
`3000`.


## 6. Problemas comunes

- **El build se queda en `cargo build --release --bin reniu-web` (#36)**: es normal. Ese paso compila ~427 dependencias de terceros y Docker no muestra progreso dentro de un `RUN` hasta que termina. En un VPS de 2 vCPU puede tardar 20-60 minutos. Verifica que siga vivo con `docker stats` o `top` (debe haber `rustc` al 100 %). Si el proceso desaparece, revisa `dmesg | grep -i oom` y baja `CARGO_BUILD_JOBS` a `1` con un build arg. También puedes añadir swap al servidor.
- **`POSTGRES_PASSWORD is missing a value`**: configúrala en Dokploy. El compose tiene un valor por defecto solo para evitar que falle la interpolación, pero debes cambiarlo.
- **La web muestra 404**: el dominio está apuntando al puerto equivocado. Debe ir a `web:3000`.
- **Login no persiste**: `COOKIE_SECURE=true` sin HTTPS. Usa HTTPS o pon `false` para pruebas.
- **No aparece el admin**: revisa que `ADMIN_EMAIL` y `ADMIN_PASSWORD` estén definidos y que las migraciones hayan corrido. Los logs muestran el resultado del seed.
- **Error de compilación por memoria en el VPS**: reduce la concurrencia con `CARGO_BUILD_JOBS=1` (build arg) o compila la imagen en GitHub Actions y despliega por imagen.
