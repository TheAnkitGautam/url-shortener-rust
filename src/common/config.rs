use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub jwt_expiry_minutes: i64,
    pub refresh_token_expiry_days: i64,
    pub aws_region: String,
    pub sqs_click_events_queue_url: String,
    pub ses_from_email: String,
    pub base_url: String,
    pub port: u16,
    pub cors_origins: Vec<String>,
    pub use_redirect_cache: bool,
    pub use_click_counters: bool,
    pub otp_expiry_seconds: u64,
    pub otp_secret: String,
    pub otp_resend_cooldown_seconds: u64,
    pub otp_max_resends_per_hour: i64,
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();
        let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        let otp_secret = std::env::var("OTP_SECRET").unwrap_or_else(|_| jwt_secret.clone());
        let cors_origins = std::env::var("CORS_ORIGINS")
            .unwrap_or_else(|_| {
                "http://localhost:3000,http://localhost:5173,https://localhost:5173,https://link.ankitgautam.xyz"
                    .to_string()
            })
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        Self {
            database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            redis_url: std::env::var("REDIS_URL").expect("REDIS_URL must be set"),
            jwt_secret,
            jwt_issuer: std::env::var("JWT_ISSUER").unwrap_or_else(|_| "url-shortener".to_string()),
            jwt_audience: std::env::var("JWT_AUDIENCE")
                .unwrap_or_else(|_| "url-shortener-web".to_string()),
            jwt_expiry_minutes: std::env::var("JWT_EXPIRY_MINUTES")
                .unwrap_or("60".to_string())
                .parse()
                .unwrap_or(60),
            refresh_token_expiry_days: std::env::var("REFRESH_TOKEN_EXPIRY_DAYS")
                .unwrap_or("7".to_string())
                .parse()
                .unwrap_or(7),
            aws_region: std::env::var("AWS_REGION").unwrap_or("ap-south-1".to_string()),
            sqs_click_events_queue_url: std::env::var("SQS_CLICK_EVENTS_QUEUE_URL")
                .unwrap_or_default(),
            ses_from_email: std::env::var("SES_FROM_EMAIL").unwrap_or_default(),
            base_url: std::env::var("BASE_URL").unwrap_or("http://localhost:8080".to_string()),
            port: std::env::var("PORT")
                .unwrap_or("8080".to_string())
                .parse()
                .unwrap_or(8080),
            cors_origins,
            use_redirect_cache: std::env::var("USE_REDIRECT_CACHE")
                .unwrap_or("true".to_string())
                .parse()
                .unwrap_or(true),
            use_click_counters: std::env::var("USE_CLICK_COUNTERS")
                .unwrap_or("true".to_string())
                .parse()
                .unwrap_or(true),
            otp_expiry_seconds: std::env::var("OTP_EXPIRY_SECONDS")
                .unwrap_or("300".to_string())
                .parse()
                .unwrap_or(300),
            otp_secret,
            otp_resend_cooldown_seconds: std::env::var("OTP_RESEND_COOLDOWN_SECONDS")
                .unwrap_or("60".to_string())
                .parse()
                .unwrap_or(60),
            otp_max_resends_per_hour: std::env::var("OTP_MAX_RESENDS_PER_HOUR")
                .unwrap_or("3".to_string())
                .parse()
                .unwrap_or(3),
        }
    }
}