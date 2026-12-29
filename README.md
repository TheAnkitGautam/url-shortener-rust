# URL Shortener — Rust / Axum

A production-style URL shortening and analytics platform built with Rust.

## Stack

- **Web**: Axum 0.7 + Tokio
- **Database**: PostgreSQL via sqlx (compile-time checked queries)
- **Cache**: Redis via fred
- **Messaging**: Amazon SQS (async click event processing)
- **Email**: Amazon SES (OTP verification)
- **Auth**: JWT access tokens + bcrypt-hashed refresh tokens with rotation

## Features

- User registration with email OTP verification
- JWT authentication with refresh token rotation and replay prevention
- Short link creation with optional custom codes
- A/B testing with weighted traffic splitting across variants
- Redis-cached redirects (cache-aside pattern)
- Click event pipeline: fire-and-forget SQS enqueue → background worker → PostgreSQL
- Max clicks and expiry enforcement via Redis counters
- Analytics API: total clicks, unique IPs, per-variant breakdown
- Paginated link management (CRUD)

## Running Locally

```bash
# Copy and fill env
cp .env.example .env

# Run PostgreSQL and Redis (Docker)
docker run -d -p 5432:5432 -e POSTGRES_PASSWORD=password -e POSTGRES_DB=url_shortener postgres:16
docker run -d -p 6379:6379 redis:7

# Build and run
cargo run
```

## Load Test Result

Tested with k6 on a single ECS Fargate task (0.5 vCPU, 1 GB RAM):

| Redis | RPS | p95 latency |
|-------|-----|-------------|
| Enabled | 400 | ~88ms |
| Disabled | 400 | ~3,000ms |

## Project Structure

```
src/
├── main.rs              # App state, router, server startup
├── common/
│   ├── config.rs        # Config from environment
│   ├── errors.rs        # AppError -> HTTP response mapping
│   └── pagination.rs    # Paged results
├── models/              # Database row structs (sqlx FromRow)
├── features/
│   ├── auth/            # Register, login, OTP, refresh, logout
│   ├── links/           # CRUD + analytics
│   └── redirect/        # Redirect handler (hot path)
└── infrastructure/
    ├── auth/            # JWT generation/validation, extractor
    ├── cache/           # Redis wrapper, cache keys, cached DTOs
    ├── email/           # SES OTP sender
    ├── sqs/             # SQS enqueue service + message types
    └── workers/         # Background click event consumer
```
