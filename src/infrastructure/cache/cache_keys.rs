pub fn redirect_key(code: &str) -> String {
    format!("redirect:{}", code)
}

pub fn clicks_key(code: &str) -> String {
    format!("clicks:v2:{}", code)
}

pub fn otp_key(email: &str) -> String {
    format!("otp:{}", email.to_lowercase())
}

pub fn otp_cooldown_key(email: &str) -> String {
    format!("otp-cooldown:{}", email.to_lowercase())
}

pub fn otp_resends_key(email: &str) -> String {
    format!("otp-resends:{}", email.to_lowercase())
}

pub fn link_create_ratelimit_key(user_id: uuid::Uuid, date_yyyymmdd: &str) -> String {
    format!("ratelimit:links:create:{}:{}", user_id, date_yyyymmdd)
}