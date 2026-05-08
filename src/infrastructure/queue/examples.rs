use super::*;
use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Debug, Serialize, Deserialize)]
pub struct EmailMessage {
    pub to: String,
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserCreatedEvent {
    pub user_id: String,
    pub email: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub struct EmailHandler;

#[async_trait]
impl MessageHandler for EmailHandler {
    async fn handle(&self, message: QueueMessage) -> Result<()> {
        let email: EmailMessage = serde_json::from_value(message.payload)?;
        
        info!("Processing email to: {}", email.to);
        info!("Subject: {}", email.subject);
        info!("Body: {}", email.body);
        
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        
        info!("Email sent successfully to: {}", email.to);
        Ok(())
    }
}

pub struct UserEventHandler;

#[async_trait]
impl MessageHandler for UserEventHandler {
    async fn handle(&self, message: QueueMessage) -> Result<()> {
        let user_event: UserCreatedEvent = serde_json::from_value(message.payload)?;
        
        info!("Processing user created event for: {}", user_event.user_id);
        
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        
        info!("User event processed successfully for: {}", user_event.user_id);
        Ok(())
    }
}

pub async fn run_example() -> Result<()> {
    use crate::config::Settings;
    
    let settings = Settings::load()?;
    let rabbitmq_config = RabbitMQConfig {
        url: settings.rabbitmq.url,
        exchange_name: settings.rabbitmq.exchange_name,
        dead_letter_exchange: settings.rabbitmq.dead_letter_exchange,
        prefetch_count: settings.rabbitmq.prefetch_count,
    };

    let manager = RabbitMQManager::new(rabbitmq_config).await?;
    let producer = manager.producer();

    let email_message = EmailMessage {
        to: "user@example.com".to_string(),
        subject: "Welcome!".to_string(),
        body: "Welcome to our platform!".to_string(),
    };

    producer.publish_json("email.send", &email_message).await?;
    info!("Published email message");

    let user_event = UserCreatedEvent {
        user_id: uuid::Uuid::new_v4().to_string(),
        email: "newuser@example.com".to_string(),
        created_at: chrono::Utc::now(),
    };

    producer.publish_json("user.created", &user_event).await?;
    info!("Published user created event");

    let email_consumer = manager.consumer("email_queue", "email.send").await?;
    let user_consumer = manager.consumer("user_events_queue", "user.created").await?;

    let email_handler = EmailHandler;
    let user_handler = UserEventHandler;

    tokio::select! {
        result = email_consumer.consume(email_handler) => {
            if let Err(e) = result {
                tracing::error!("Email consumer error: {:?}", e);
            }
        }
        result = user_consumer.consume(user_handler) => {
            if let Err(e) = result {
                tracing::error!("User consumer error: {:?}", e);
            }
        }
    }

    manager.close().await?;
    Ok(())
}