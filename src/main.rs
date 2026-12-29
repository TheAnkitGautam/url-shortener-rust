mod common;
mod features;
mod infrastructure;
mod models;

use axum::{
    extract::State,
    http::{header, HeaderValue, Method, StatusCode},
    routing::{get, post},
    Router,
};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use common::config::AppConfig;
use infrastructure::{
    cache::redis_cache::RedisCache, email::ses_service::SesService, sqs::sqs_service::SqsService,
};

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    pub redis: RedisCache,
    pub sqs: SqsService,
    pub ses: SesService,
    pub config: Arc<AppConfig>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Arc::new(AppConfig::from_env());
    if !config.use_click_counters {
        tracing::warn!("USE_CLICK_COUNTERS=false: max-click limits are not enforced");
    }

    // Database
    let db = PgPoolOptions::new()
        .max_connections(20)
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("Failed to run migrations");

    // Redis
    let redis = RedisCache::new(&config.redis_url)
        .await
        .expect("Failed to connect to Redis");

    // AWS
    let aws_config = aws_config::defaults(aws_config::BehaviorVersion::latest())
        .region(aws_config::Region::new(config.aws_region.clone()))
        .load()
        .await;

    let sqs_client = aws_sdk_sqs::Client::new(&aws_config);
    let ses_client = aws_sdk_sesv2::Client::new(&aws_config);

    let sqs = SqsService::new(
        sqs_client.clone(),
        config.sqs_click_events_queue_url.clone(),
    );

    let ses = SesService::new(ses_client, config.ses_from_email.clone());

    let state = AppState {
        db: db.clone(),
        redis,
        sqs,
        ses,
        config: config.clone(),
    };

    // Background click-event worker
    if !config.sqs_click_events_queue_url.is_empty() {
        let worker_sqs = sqs_client.clone();
        let worker_db = db.clone();
        let worker_queue = config.sqs_click_events_queue_url.clone();

        tokio::spawn(async move {
            infrastructure::workers::click_event_worker::run_click_event_worker(
                worker_sqs,
                worker_db,
                worker_queue,
            )
            .await;
        });
    } else {
        tracing::warn!("SQS_CLICK_EVENTS_QUEUE_URL is empty; ClickEventWorker disabled");
    }

    let allowed_origins: Vec<HeaderValue> = config
        .cors_origins
        .iter()
        .filter_map(|o| o.parse::<HeaderValue>().ok())
        .collect();

    // Routes
    let app = Router::new()
        // Public redirect
        .route("/:code", get(features::redirect::handler::redirect))
        // Authentication
        .route(
            "/api/auth/register",
            post(features::auth::handlers::register),
        )
        .route(
            "/api/auth/verify-email",
            post(features::auth::handlers::verify_email),
        )
        .route(
            "/api/auth/resend-otp",
            post(features::auth::handlers::resend_otp),
        )
        .route("/api/auth/login", post(features::auth::handlers::login))
        .route(
            "/api/auth/refresh-token",
            post(features::auth::handlers::refresh_token),
        )
        .route("/api/auth/logout", post(features::auth::handlers::logout))
        // Link management
        .route(
            "/api/links",
            post(features::links::handlers::create_link).get(features::links::handlers::get_links),
        )
        .route(
            "/api/links/:code",
            get(features::links::handlers::get_link)
                .patch(features::links::handlers::update_link)
                .delete(features::links::handlers::delete_link),
        )
        .route(
            "/api/links/:code/analytics",
            get(features::links::handlers::get_analytics),
        )
        // Health checks (liveness & readiness for ECS/ALB)
        .route("/health", get(|| async { "OK" }))
        .route("/health/ready", get(readiness_check))
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(allowed_origins)
                .allow_credentials(true)
                .allow_methods([
                    Method::GET,
                    Method::POST,
                    Method::PUT,
                    Method::PATCH,
                    Method::DELETE,
                    Method::OPTIONS,
                ])
                .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]),
        )
        .with_state(state);

    let addr = format!("0.0.0.0:{}", config.port);

    tracing::info!("Server running on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .expect("Server error");
}

async fn readiness_check(State(state): State<AppState>) -> StatusCode {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.db)
        .await
    {
        Ok(_) => StatusCode::OK,
        Err(err) => {
            tracing::error!("Readiness check failed: {:?}", err);
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("Shutdown signal received, draining connections...");
}
