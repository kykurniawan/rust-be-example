use anyhow::Result;
use clap::{Args, Subcommand};
use tracing::{info, debug};
use crate::{config::{Settings, init_tracing}, infrastructure::queue::{RabbitMQManager, RabbitMQConfig}};

#[derive(Debug, Args)]
pub struct QueueCommand {
    #[command(subcommand)]
    pub action: QueueAction,
}

#[derive(Debug, Subcommand)]
pub enum QueueAction {
    Test,
    HealthCheck,
    Example,
}

impl QueueCommand {
    pub async fn execute(&self) -> Result<()> {
        init_tracing();
        match &self.action {
            QueueAction::Test => self.test_connection().await,
            QueueAction::HealthCheck => self.health_check().await,
            QueueAction::Example => self.run_example().await,
        }
    }

    async fn test_connection(&self) -> Result<()> {
        info!("Testing RabbitMQ connection...");
        
        let settings = Settings::load()?;
        debug!("Loaded settings successfully");
        
        let rabbitmq_config = RabbitMQConfig {
            url: settings.rabbitmq.url.clone(),
            exchange_name: settings.rabbitmq.exchange_name.clone(),
            dead_letter_exchange: settings.rabbitmq.dead_letter_exchange.clone(),
            prefetch_count: settings.rabbitmq.prefetch_count,
        };
        
        info!("Connecting to RabbitMQ at: {}", rabbitmq_config.url);
        debug!("RabbitMQ config: {:?}", rabbitmq_config);

        let manager = RabbitMQManager::new(rabbitmq_config).await?;
        info!("✅ Successfully connected to RabbitMQ");

        let producer = manager.producer();
        let test_message = serde_json::json!({
            "test": true,
            "timestamp": chrono::Utc::now(),
            "message": "Hello from RabbitMQ test!"
        });

        producer.publish_json("test.message", &test_message).await?;
        info!("✅ Successfully published test message");

        manager.close().await?;
        info!("✅ Connection closed successfully");

        Ok(())
    }

    async fn health_check(&self) -> Result<()> {
        info!("Performing RabbitMQ health check...");
        
        let settings = Settings::load()?;
        let rabbitmq_config = RabbitMQConfig {
            url: settings.rabbitmq.url,
            exchange_name: settings.rabbitmq.exchange_name,
            dead_letter_exchange: settings.rabbitmq.dead_letter_exchange,
            prefetch_count: settings.rabbitmq.prefetch_count,
        };

        let manager = RabbitMQManager::new(rabbitmq_config).await?;
        
        match manager.health_check().await? {
            true => {
                info!("✅ RabbitMQ is healthy");
            }
            false => {
                info!("❌ RabbitMQ health check failed");
            }
        }

        manager.close().await?;
        Ok(())
    }

    async fn run_example(&self) -> Result<()> {
        info!("Running RabbitMQ example...");
        crate::infrastructure::queue::examples::run_example().await
    }
}