mod common;
mod features;
mod infrastructure;
mod models;

use axum::http::{header, HeaderValue, Method};
use axum::{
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
        // Health
        .route("/health", get(|| async { "OK" }))
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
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

    axum::serve(listener, app).await.expect("Server error");
}
