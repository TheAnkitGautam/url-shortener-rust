# URL Shortener — Rust / Axum + React

A URL shortening and A/B testing application built with Rust (Axum, SQLx, Tokio) and React (Vite, TypeScript).

## What you can do

Shorten URLs, split traffic across variants, set optional limits and inspect click analytics.

## Using the app

Register with a name, email and password, then verify the email code. For the local Compose stack, find the verification email in the SES inbox at http://localhost:8005.

From Links, choose New link. Enter a valid destination URL and optionally a custom code, expiry in the future and a positive click limit. Submit, then use Copy or Open on the detail page.

For A/B testing, choose the A/B mode, provide each destination and set traffic percentages that total 100%. Each visit selects a variant; small samples may not match the configured split exactly.

Open a link's detail page to edit or clear its expiry and click cap. Analytics provides totals, time ranges, referrers, user agents and variant breakdowns. Click events are processed asynchronously, so refresh after a short delay.

Click caps depend on Redis counters when USE_CLICK_COUNTERS is enabled. Event delivery is asynchronous; Redis loss or failed event enqueue can make counts diverge. Do not rely on this as strict durable accounting. When USE_CLICK_COUNTERS is false, the redirect handler does not enforce the maximum.

## Project Structure

```
.
├── Cargo.toml
├── Dockerfile                   # Production API image (AWS ECS-ready, non-root)
├── docker-compose.yml           # Full local stack (Postgres, Redis, SQS/SES mocks, API, Web)
├── migrations/                  # PostgreSQL SQLx migrations
├── src/
│   ├── main.rs                  # Router, graceful SIGTERM shutdown, /health & /health/ready
│   ├── common/                  # Config, AppError, Pagination
│   ├── models/                  # SQLx row structs
│   ├── features/
│   │   ├── auth/                # Register, login, OTP, SHA-256 refresh tokens, logout
│   │   ├── links/               # CRUD, rate limits, analytics
│   │   └── redirect/            # Redis-cached redirect + A/B split + SQS enqueue
│   └── infrastructure/          # JWT, Redis cache, SES, SQS, ClickEventWorker
├── frontend/                    # React + Vite SPA
│   └── src/
│       ├── app/                 # Router, providers, protected routes
│       ├── components/          # Shared & UI primitives
│       ├── features/            # Auth, dashboard, links
│       ├── layouts/             # Auth & dashboard shells
│       └── lib/                 # API client, token store, error & date helpers
└── docker/
    ├── web/
    │   ├── Dockerfile           # Production Nginx SPA image (ECS-ready)
    │   └── nginx.conf           # SPA fallback, /nginx-health, /api/ proxy
    └── local/                   # Local-only AWS emulators (ElasticMQ + SES v2 local)
        ├── aws-proxy.nginx.conf
        ├── elasticmq.conf
        └── ses.Dockerfile
```

## Running Locally (Docker Compose)

Install and start Docker Desktop with Compose. From the repository root, run the command below. The first build may take several minutes; the API runs database migrations at startup.

```bash
docker compose up --build
```

- **Web UI**: http://localhost:3000 (proxies `/api/` to `api:8080`)
- **API / Redirects**: http://localhost:8080
- **Local SES Inbox UI**: http://localhost:8005
- **Local SQS UI**: http://localhost:9325

Check services with `docker compose ps` and inspect logs with `docker compose logs -f api web`. Ensure ports 3000, 8080, 8005, 9325, 15432 and 6379 are free.

Stop with Ctrl+C in the foreground terminal, or use `docker compose down`. The named PostgreSQL volume remains; adding `-v` removes it and the local database. The SES and SQS services are local emulators, not production AWS services.

## Configuration

The Compose file supplies local development values. Review `.env.example` and `src/common/config.rs` for API settings. Do not reuse local JWT or OTP secrets in a public deployment.

Configure DATABASE_URL and REDIS_URL, JWT_SECRET and OTP_SECRET, BASE_URL and CORS_ORIGINS, and the AWS region, SQS queue URL and SES sender for the target environment. Provision the corresponding services and credentials separately.

## Building images for AWS ECS

1. **Build API image** (use an IAM task role in ECS rather than static AWS keys):
   ```bash
   docker build -t <ecr-repo>/url-shortener-api:latest -f Dockerfile .
   ```
   - Health checks: `GET /health` (liveness) and `GET /health/ready` (DB readiness).
   - Graceful shutdown: handles `SIGTERM` for zero-downtime rolling deployments.

2. **Build web image**:
   ```bash
   docker build -t <ecr-repo>/url-shortener-web:latest -f docker/web/Dockerfile \
     --build-arg VITE_API_BASE_URL=https://api.yourdomain.com \
     --build-arg VITE_SHORT_LINK_BASE_URL=https://yourdomain.com \
    . .
   ```
   - Or omit `VITE_API_BASE_URL` if your ALB routes `/api/*` to the API target group and `/` to the Web target group.
   - Health check: `GET /nginx-health`.

## Troubleshooting

If the UI cannot reach the API, check the Compose service status and logs, confirm the ports above are available, and allow time for the first build and migrations.

If a code does not arrive locally, check the SES inbox at http://localhost:8005 and the API logs. In production, check the SES sender and permissions.