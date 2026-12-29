use aws_sdk_sqs::Client as SqsClient;
use serde::Serialize;

use crate::common::errors::{AppError, AppResult};

#[derive(Clone)]
pub struct SqsService {
    client: SqsClient,
    queue_url: String,
}

impl SqsService {
    pub fn new(client: SqsClient, queue_url: String) -> Self {
        Self { client, queue_url }
    }

    pub async fn enqueue<T: Serialize>(&self, message: &T) -> AppResult<()> {
        let body =
            serde_json::to_string(message).map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;

        self.client
            .send_message()
            .queue_url(&self.queue_url)
            .message_body(body)
            .send()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;

        Ok(())
    }
}
