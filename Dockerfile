# Stage 1: Build Vue 3 + Nuxt UI assets
FROM node:22-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY public ./public
RUN npm run build

# Stage 2: Build release Rust binary
FROM rust:1-bookworm AS backend
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev libpq-dev && rm -rf /var/lib/apt/lists/*
# Compile dependencies in their own layer, which is reused until Cargo.toml or Cargo.lock changes.
# The placeholder crate is then cleaned so cargo always rebuilds the real one.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src \
    && echo 'fn main() {}' > src/main.rs \
    && touch src/lib.rs \
    && cargo build --release --locked \
    && cargo clean --release --package wishflow \
    && rm -r src
COPY build.rs ./
COPY src ./src
COPY database ./database
COPY resources/views ./resources/views
COPY --from=frontend /app/public/build ./public/build
RUN cargo build --release --locked

# Stage 3: Minimal runtime image
FROM debian:bookworm-slim AS runtime
WORKDIR /app
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 libpq5 curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system wishflow \
    && useradd --system --gid wishflow --home-dir /app --shell /usr/sbin/nologin wishflow

COPY --from=backend /app/target/release/wishflow /usr/local/bin/wishflow
COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views
COPY docker-entrypoint.sh /usr/local/bin/docker-entrypoint.sh
RUN chmod +x /usr/local/bin/docker-entrypoint.sh \
    && mkdir -p /app/storage/app /app/storage/logs \
    && chown -R wishflow:wishflow /app

USER wishflow

ENV APP_ENV=production \
    APP_DEBUG=false \
    APP_HOST=0.0.0.0 \
    APP_PORT=8000

EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8000/up || exit 1

ENTRYPOINT ["/usr/local/bin/docker-entrypoint.sh"]
