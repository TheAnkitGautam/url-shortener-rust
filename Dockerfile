
# syntax=docker/dockerfile:1

# =========================================================
# 1. FRONTEND BUILD
# =========================================================
FROM node:24-alpine AS frontend

WORKDIR /app/frontend

# Install dependencies only when package files change
COPY frontend/package.json frontend/package-lock.json ./

RUN --mount=type=cache,target=/root/.npm \
    npm ci

# Build React application
COPY frontend/ ./

RUN npm run build


# =========================================================
# 2. RUST BASE IMAGE
# =========================================================
FROM rust:1.101-slim-bookworm AS rust-base

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        cmake \
        pkg-config \
        libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Install cargo-chef
RUN cargo install cargo-chef --locked

WORKDIR /app

ENV SQLX_OFFLINE=true


# =========================================================
# 3. RUST DEPENDENCY PLANNER
# =========================================================
FROM rust-base AS planner

COPY . .

# Generate dependency recipe
RUN cargo chef prepare --recipe-path recipe.json


# =========================================================
# 4. RUST BUILDER
# =========================================================
FROM rust-base AS builder

# Copy dependency recipe
COPY --from=planner /app/recipe.json recipe.json

# Compile dependencies separately.
# This layer is reused when application source files change.
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    cargo chef cook --release --recipe-path recipe.json

# Copy application source
COPY . .

# Compile application using cached dependencies
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/usr/local/cargo/git,sharing=locked \
    cargo build --release --bin url_shortener \
    && cp target/release/url_shortener /usr/local/bin/url_shortener


# =========================================================
# 5. PRODUCTION RUNTIME
# =========================================================
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /usr/local/bin/url_shortener ./url_shortener

COPY --from=builder /app/migrations ./migrations

COPY --from=frontend /app/frontend/dist ./frontend/dist

EXPOSE 8080

CMD ["./url_shortener"]
