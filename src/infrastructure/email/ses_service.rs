use aws_sdk_sesv2::{
    types::{Body, Content, Destination, EmailContent, Message},
    Client as SesClient,
};

use crate::common::errors::{AppError, AppResult};

#[derive(Clone)]
pub struct SesService {
    client: SesClient,
    from_email: String,
}

impl SesService {
    pub fn new(client: SesClient, from_email: String) -> Self {
        Self { client, from_email }
    }

    pub async fn send_otp(&self, to_email: &str, otp: &str) -> AppResult<()> {
        let subject = Content::builder()
            .data("Your verification code")
            .charset("UTF-8")
            .build()
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;

        let body_text = Content::builder()
            .data(format!("Your OTP is: {}. It expires in 5 minutes.", otp))
            .charset("UTF-8")
            .build()
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;

        let body = Body::builder().text(body_text).build();

        let message = Message::builder().subject(subject).body(body).build();

        let email_content = EmailContent::builder().simple(message).build();

        let destination = Destination::builder().to_addresses(to_email).build();

        self.client
            .send_email()
            .from_email_address(&self.from_email)
            .destination(destination)
            .content(email_content)
            .send()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;

        Ok(())
    }
}
