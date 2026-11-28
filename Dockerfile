# RENIU Solar Platform — Dockerfile
# Un solo contenedor: web SSR + API embebido + formularios + login.

# ─── Stage 1: Build ───────────────────────────────────────────────────────────
FROM rust:1.100-slim-bookworm AS builder

# Jobs de compilación. En VPS con poca RAM, 2 evita que rustc/linker sean
# terminados por OOM. Se puede subir con:
#   docker build --build-arg CARGO_BUILD_JOBS=4 ...
ARG CARGO_BUILD_JOBS=2
ENV CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS}
ENV CARGO_TERM_COLOR=never
ENV CARGO_NET_RETRY=10
ENV CARGO_HTTP_TIMEOUT=120

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copiar manifiestos primero para aprovechar cache de layers
COPY Cargo.toml Cargo.lock ./
COPY apps/api/Cargo.toml apps/api/
COPY apps/web/Cargo.toml apps/web/
COPY crates/core/Cargo.toml crates/core/
COPY crates/database/Cargo.toml crates/database/
COPY crates/authentication/Cargo.toml crates/authentication/
COPY crates/authorization/Cargo.toml crates/authorization/
COPY crates/employees/Cargo.toml crates/employees/
COPY crates/public_profiles/Cargo.toml crates/public_profiles/
COPY crates/website/Cargo.toml crates/website/
COPY crates/catalog/Cargo.toml crates/catalog/
COPY crates/excel_import/Cargo.toml crates/excel_import/
COPY crates/solar_engine/Cargo.toml crates/solar_engine/
COPY crates/engineering/Cargo.toml crates/engineering/
COPY crates/labor/Cargo.toml crates/labor/
COPY crates/pricing/Cargo.toml crates/pricing/
COPY crates/discounts/Cargo.toml crates/discounts/
COPY crates/quotations/Cargo.toml crates/quotations/
COPY crates/financial/Cargo.toml crates/financial/
COPY crates/documents/Cargo.toml crates/documents/
COPY crates/audit/Cargo.toml crates/audit/

# Crear archivos dummy para cachear dependencias de terceros
RUN find . -name "Cargo.toml" -not -path "./Cargo.toml" | while read f; do \
    dir=$(dirname $f); \
    mkdir -p "$dir/src"; \
    echo "pub fn placeholder() {}" > "$dir/src/lib.rs"; \
  done && \
  mkdir -p apps/api/src && echo "fn main() {}" > apps/api/src/main.rs && \
  mkdir -p apps/web/src && echo "fn main() {}" > apps/web/src/main.rs

# Precompila las dependencias de terceros (~427 crates) para cachear la capa.
# Este es el paso más lento del primer build: 20-60 min según CPU/RAM.
# Docker no muestra progreso dentro de un RUN hasta que termina, por eso
# parece "congelado". No se silencia el error: si falla, queda en el log y el
# build final reintenta lo que falte.
RUN cargo build --release --locked --bin reniu-web \
    || echo "AVISO: precompilación parcial; el build final reintentará lo que falte"

# Copiar código real. El `touch` fuerza a Cargo a recompilar los crates del
# workspace y evita reutilizar los artefactos dummy del cache.
COPY . .
RUN find . -name "*.rs" -exec touch {} + && \
    cargo build --release --locked --bin reniu-web

# ─── Stage 2: Runtime ─────────────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    curl \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -ms /bin/bash reniu

WORKDIR /app
COPY --from=builder /app/target/release/reniu-web .

RUN mkdir -p /app/storage && chown -R reniu:reniu /app

USER reniu

EXPOSE 3000

ENV WEB_ADDR=0.0.0.0:3000
ENV STORAGE_PATH=/app/storage

HEALTHCHECK --interval=30s --timeout=10s --start-period=15s --retries=3 \
    CMD curl -f http://localhost:3000/health || exit 1

CMD ["./reniu-web"]
