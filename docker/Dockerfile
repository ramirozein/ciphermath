# syntax=docker/dockerfile:1
FROM oven/bun:1.4.5 AS bun
FROM rust:1.100.0-slim-bookworm AS wasm
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends clang llvm && rustup target add wasm32-unknown-unknown
COPY Cargo.toml Cargo.lock ./
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    version="$(awk -F '"' '/^name = "wasm-bindgen"$/ {getline; print $2; exit}' Cargo.lock)" && \
    cargo install --locked --version "=$version" --bin wasm-bindgen wasm-bindgen-cli
COPY --from=bun /usr/local/bin/bun /usr/local/bin/bun
COPY core ./core
COPY scripts/typescript/build-wasm.ts ./scripts/typescript/
COPY web/src/js/wasm/types.ts ./web/src/js/wasm/
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,id=ciphermath-wasm,target=/app/target,sharing=locked \
    bun scripts/typescript/build-wasm.ts

FROM bun AS assets
USER root
WORKDIR /app/web
COPY web/package.json web/bun.lock ./
RUN --mount=type=cache,target=/root/.bun/install/cache bun install --frozen-lockfile
COPY web ./
COPY --from=wasm /app/web/src/generated ./src/generated
COPY --from=wasm /app/web/src/js/wasm/generated ./src/js/wasm/generated
ARG APP_URL=https://ciphermath.org
ARG CONTACT_EMAIL
ARG GOOGLE_SITE_VERIFICATION
ENV ASTRO_TELEMETRY_DISABLED=1
RUN bun run build:assets && test -s ../public/index.html && test -s ../public/downloads.html

FROM bun AS web
WORKDIR /app
ENV PORT=5173
COPY --from=assets /app/public ./public
COPY web/server.ts ./web/server.ts
USER bun
EXPOSE 5173
CMD ["bun", "web/server.ts"]
