pub fn redirect_key(code: &str) -> String {
    format!("redirect:{}", code)
}

pub fn clicks_key(code: &str) -> String {
    format!("clicks:{}", code)
}

pub fn otp_key(email: &str) -> String {
    format!("otp:{}", email.to_lowercase())
}

pub fn otp_attempts_key(email: &str) -> String {
    format!("otp_attempts:{}", email.to_lowercase())
}
