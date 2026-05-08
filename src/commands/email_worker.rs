use anyhow::Result;
use clap::{Args, Subcommand};
use std::sync::Arc;
use tracing::{info, error};

use crate::{
    config::{Settings, init_tracing},
    infrastructure::{
        queue::{RabbitMQManager, RabbitMQConfig},
        email::{RabbitMQEmailService, EmailHandler, EmailMessage},
    },
};

#[derive(Debug, Args)]
pub struct EmailWorkerCommand {
    #[command(subcommand)]
    pub action: EmailWorkerAction,
}

#[derive(Debug, Subcommand)]
pub enum EmailWorkerAction {
    #[command(about = "Start all email queue workers")]
    StartAll,
    #[command(about = "Start critical priority email worker")]
    Critical,
    #[command(about = "Start high priority email worker")]
    High,
    #[command(about = "Start normal priority email worker")]
    Normal,
    #[command(about = "Start low priority email worker")]
    Low,
    #[command(about = "Test email sending")]
    Test,
}

impl EmailWorkerCommand {
    pub async fn execute(&self) -> Result<()> {
        init_tracing();
        
        match &self.action {
            EmailWorkerAction::StartAll => self.start_all_workers().await,
            EmailWorkerAction::Critical => self.start_worker("email.critical", "critical_email_queue").await,
            EmailWorkerAction::High => self.start_worker("email.high", "high_email_queue").await,
            EmailWorkerAction::Normal => self.start_worker("email.normal", "normal_email_queue").await,
            EmailWorkerAction::Low => self.start_worker("email.low", "low_email_queue").await,
            EmailWorkerAction::Test => self.test_email_system().await,
        }
    }

    async fn start_all_workers(&self) -> Result<()> {
        info!("Starting all email queue workers...");
        
        let settings = Settings::load()?;
        let rabbitmq_config = RabbitMQConfig {
            url: settings.rabbitmq.url.clone(),
            exchange_name: settings.rabbitmq.exchange_name.clone(),
            dead_letter_exchange: settings.rabbitmq.dead_letter_exchange.clone(),
            prefetch_count: settings.rabbitmq.prefetch_count,
        };

        let manager = Arc::new(RabbitMQManager::new(rabbitmq_config).await?);
        let rabbitmq_producer = Arc::new(manager.producer());
        let email_service = Arc::new(RabbitMQEmailService::new(&settings, rabbitmq_producer)?);

        // Create handlers
        let critical_handler = EmailHandler::new(Arc::clone(&email_service));
        let high_handler = EmailHandler::new(Arc::clone(&email_service));
        let normal_handler = EmailHandler::new(Arc::clone(&email_service));
        let low_handler = EmailHandler::new(Arc::clone(&email_service));

        // Create consumers
        let critical_consumer = manager.consumer("critical_email_queue", "email.critical").await?;
        let high_consumer = manager.consumer("high_email_queue", "email.high").await?;
        let normal_consumer = manager.consumer("normal_email_queue", "email.normal").await?;
        let low_consumer = manager.consumer("low_email_queue", "email.low").await?;

        info!("All email workers started, processing messages...");

        // Start all consumers concurrently
        tokio::select! {
            result = critical_consumer.consume(critical_handler) => {
                error!("Critical email worker stopped: {:?}", result);
            }
            result = high_consumer.consume(high_handler) => {
                error!("High priority email worker stopped: {:?}", result);
            }
            result = normal_consumer.consume(normal_handler) => {
                error!("Normal priority email worker stopped: {:?}", result);
            }
            result = low_consumer.consume(low_handler) => {
                error!("Low priority email worker stopped: {:?}", result);
            }
            _ = tokio::signal::ctrl_c() => {
                info!("Shutdown signal received, stopping email workers...");
            }
        }

        Arc::try_unwrap(manager)
            .map_err(|_| anyhow::anyhow!("Failed to unwrap manager"))?
            .close()
            .await?;
        info!("All email workers stopped");
        Ok(())
    }

    async fn start_worker(&self, routing_key: &str, queue_name: &str) -> Result<()> {
        info!("Starting email worker for queue: {}", queue_name);
        
        let settings = Settings::load()?;
        let rabbitmq_config = RabbitMQConfig {
            url: settings.rabbitmq.url.clone(),
            exchange_name: settings.rabbitmq.exchange_name.clone(),
            dead_letter_exchange: settings.rabbitmq.dead_letter_exchange.clone(),
            prefetch_count: settings.rabbitmq.prefetch_count,
        };

        let manager = RabbitMQManager::new(rabbitmq_config).await?;
        let rabbitmq_producer = Arc::new(manager.producer());
        let email_service = Arc::new(RabbitMQEmailService::new(&settings, rabbitmq_producer)?);
        let handler = EmailHandler::new(email_service);

        let consumer = manager.consumer(queue_name, routing_key).await?;

        info!("Email worker for {} started, processing messages...", queue_name);

        tokio::select! {
            result = consumer.consume(handler) => {
                error!("Email worker for {} stopped: {:?}", queue_name, result);
            }
            _ = tokio::signal::ctrl_c() => {
                info!("Shutdown signal received, stopping email worker for {}...", queue_name);
            }
        }

        manager.close().await?;
        info!("Email worker for {} stopped", queue_name);
        Ok(())
    }

    async fn test_email_system(&self) -> Result<()> {
        info!("Testing RabbitMQ email system...");
        
        let settings = Settings::load()?;
        let rabbitmq_config = RabbitMQConfig {
            url: settings.rabbitmq.url.clone(),
            exchange_name: settings.rabbitmq.exchange_name.clone(),
            dead_letter_exchange: settings.rabbitmq.dead_letter_exchange.clone(),
            prefetch_count: settings.rabbitmq.prefetch_count,
        };

        let manager = RabbitMQManager::new(rabbitmq_config).await?;
        let rabbitmq_producer = Arc::new(manager.producer());
        let email_service = RabbitMQEmailService::new(&settings, rabbitmq_producer)?;

        // Test different email types and priorities
        info!("Sending test emails...");

        // Welcome email (high priority)
        email_service.send_welcome_email(
            "test@example.com".to_string(), 
            "Test User".to_string()
        ).await?;

        // Password reset email (high priority)
        email_service.send_password_reset_email(
            "test@example.com".to_string(),
            "reset-token-123".to_string()
        ).await?;

        // Verification email (high priority)
        email_service.send_verification_email(
            "test@example.com".to_string(),
            "https://example.com/verify?token=verify-123".to_string()
        ).await?;

        // Notification email (normal priority)
        email_service.send_notification_email(
            "test@example.com".to_string(),
            "System Update".to_string(),
            "Your account settings have been updated successfully.".to_string()
        ).await?;

        // Custom low priority email
        let low_priority_email = EmailMessage::new(
            "test@example.com".to_string(),
            "Weekly Newsletter".to_string(),
            "Here's your weekly newsletter with updates...".to_string(),
        )
        .with_html(true)
        .with_priority(crate::infrastructure::email::EmailPriority::Low)
        .with_type(crate::infrastructure::email::EmailType::Marketing);

        email_service.queue_email(low_priority_email).await?;

        // Critical email (sent immediately)
        let critical_email = EmailMessage::new(
            "admin@example.com".to_string(),
            "CRITICAL: System Alert".to_string(),
            "Critical system alert detected. Immediate attention required.".to_string(),
        )
        .with_priority(crate::infrastructure::email::EmailPriority::Critical)
        .with_type(crate::infrastructure::email::EmailType::System);

        info!("Sending critical email immediately...");
        email_service.send_email_immediate(critical_email).await?;

        info!("✅ All test emails queued/sent successfully!");
        info!("📧 Check your email queues: critical_email_queue, high_email_queue, normal_email_queue, low_email_queue");

        manager.close().await?;
        Ok(())
    }
}