use aws_sdk_sqs::{types::DeleteMessageBatchRequestEntry, Client as SqsClient};

use sqlx::PgPool;
use std::time::Duration;
use tracing::{error, info};
use uuid::Uuid;

use crate::infrastructure::sqs::messages::ClickMessage;
use crate::models::click_event::ClickEvent;

pub async fn run_click_event_worker(sqs: SqsClient, db: PgPool, queue_url: String) {
    info!("ClickEventWorker started");

    loop {
        match poll_and_process(&sqs, &db, &queue_url).await {
            Ok(_) => {}
            Err(e) => {
                error!("ClickEventWorker error: {:?}", e);
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

async fn poll_and_process(
    sqs: &SqsClient,
    db: &PgPool,
    queue_url: &str,
) -> Result<(), anyhow::Error> {
    let response = sqs
        .receive_message()
        .queue_url(queue_url)
        .max_number_of_messages(10)
        .wait_time_seconds(20)
        .send()
        .await?;

    let messages = match response.messages {
        Some(msgs) if !msgs.is_empty() => msgs,
        _ => return Ok(()),
    };

    let mut click_events: Vec<ClickEvent> = Vec::new();
    let mut receipt_handles: Vec<(String, String)> = Vec::new();

    for msg in &messages {
        let body = match &msg.body {
            Some(b) => b,
            None => continue,
        };

        match serde_json::from_str::<ClickMessage>(body) {
            Ok(click_msg) => {
                click_events.push(ClickEvent {
                    id: Uuid::new_v4(),
                    short_link_id: click_msg.short_link_id,
                    variant_id: click_msg.variant_id,
                    clicked_at: click_msg.clicked_at,
                    ip_address: click_msg.ip_address,
                    user_agent: click_msg.user_agent,
                    referer: click_msg.referer,
                });
                if let (Some(id), Some(handle)) = (&msg.message_id, &msg.receipt_handle) {
                    receipt_handles.push((id.clone(), handle.clone()));
                }
            }
            Err(e) => {
                error!("Failed to deserialize click message: {:?}", e);
            }
        }
    }

    if click_events.is_empty() {
        return Ok(());
    }

    for event in &click_events {
        sqlx::query(
            "INSERT INTO click_events (id, short_link_id, variant_id, clicked_at, ip_address, user_agent, referer) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)"
        )
        .bind(event.id)
        .bind(event.short_link_id)
        .bind(event.variant_id)
        .bind(event.clicked_at)
        .bind(&event.ip_address)
        .bind(&event.user_agent)
        .bind(&event.referer)
        .execute(db)
        .await?;
    }

    if !receipt_handles.is_empty() {
        let entries: Vec<DeleteMessageBatchRequestEntry> = receipt_handles
            .into_iter()
            .map(|(id, handle)| {
                DeleteMessageBatchRequestEntry::builder()
                    .id(id)
                    .receipt_handle(handle)
                    .build()
                    .unwrap()
            })
            .collect();

        sqs.delete_message_batch()
            .queue_url(queue_url)
            .set_entries(Some(entries))
            .send()
            .await?;
    }

    Ok(())
}
