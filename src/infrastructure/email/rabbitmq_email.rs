use anyhow::Result;
use async_trait::async_trait;
use lettre::{
    message::{header::ContentType, Mailbox},
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::{
    application::errors::{AppError, AppResult},
    config::Settings,
    infrastructure::queue::{MessageHandler, QueueMessage, RabbitMQProducer},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailMessage {
    pub id: String,
    pub to: String,
    pub subject: String,
    pub body: String,
    pub is_html: bool,
    pub from_email: Option<String>,
    pub from_name: Option<String>,
    pub reply_to: Option<String>,
    pub priority: EmailPriority,
    pub email_type: EmailType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EmailPriority {
    Low,
    Normal,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EmailType {
    Welcome,
    PasswordReset,
    Notification,
    Marketing,
    System,
    Verification,
}

impl EmailMessage {
    pub fn new(to: String, subject: String, body: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            to,
            subject,
            body,
            is_html: false,
            from_email: None,
            from_name: None,
            reply_to: None,
            priority: EmailPriority::Normal,
            email_type: EmailType::Notification,
        }
    }

    pub fn with_html(mut self, is_html: bool) -> Self {
        self.is_html = is_html;
        self
    }

    pub fn with_priority(mut self, priority: EmailPriority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_type(mut self, email_type: EmailType) -> Self {
        self.email_type = email_type;
        self
    }

    pub fn with_from(mut self, email: String, name: String) -> Self {
        self.from_email = Some(email);
        self.from_name = Some(name);
        self
    }

    pub fn with_reply_to(mut self, reply_to: String) -> Self {
        self.reply_to = Some(reply_to);
        self
    }

    pub fn welcome_email(to: String, name: String) -> Self {
        Self::new(
            to,
            "Welcome to Backend API".to_string(),
            format!(
                r#"
                <html>
                <body>
                    <h1>Welcome to Backend API!</h1>
                    <p>Hello {},</p>
                    <p>Thank you for registering with Backend API. Your account has been created successfully.</p>
                    <p>Please verify your email address to get started.</p>
                    <br>
                    <p>Best regards,<br>Backend API Team</p>
                </body>
                </html>
                "#,
                name
            ),
        )
        .with_html(true)
        .with_type(EmailType::Welcome)
        .with_priority(EmailPriority::High)
    }

    pub fn password_reset_email(to: String, reset_token: String) -> Self {
        Self::new(
            to,
            "Password Reset Request".to_string(),
            format!(
                r#"
                <html>
                <body>
                    <h1>Password Reset Request</h1>
                    <p>You have requested to reset your password.</p>
                    <p>Please use the following token to reset your password: <strong>{}</strong></p>
                    <p>This token will expire in 1 hour.</p>
                    <p>If you did not request this, please ignore this email.</p>
                    <br>
                    <p>Best regards,<br>Backend API Team</p>
                </body>
                </html>
                "#,
                reset_token
            ),
        )
        .with_html(true)
        .with_type(EmailType::PasswordReset)
        .with_priority(EmailPriority::High)
    }

    pub fn verification_email(to: String, verification_link: String) -> Self {
        Self::new(
            to,
            "Verify Your Email Address".to_string(),
            format!(
                r#"
                <html>
                <body>
                    <h1>Verify Your Email Address</h1>
                    <p>Please click the link below to verify your email address:</p>
                    <p><a href="{}" style="background-color: #007bff; color: white; padding: 10px 20px; text-decoration: none; border-radius: 5px;">Verify Email</a></p>
                    <p>Or copy and paste this link in your browser:</p>
                    <p>{}</p>
                    <p>This link will expire in 24 hours.</p>
                    <br>
                    <p>Best regards,<br>Backend API Team</p>
                </body>
                </html>
                "#,
                verification_link, verification_link
            ),
        )
        .with_html(true)
        .with_type(EmailType::Verification)
        .with_priority(EmailPriority::High)
    }

    pub fn notification_email(to: String, title: String, message: String) -> Self {
        Self::new(
            to,
            format!("Notification: {}", title),
            format!(
                r#"
                <html>
                <body>
                    <h1>{}</h1>
                    <p>{}</p>
                    <br>
                    <p>Best regards,<br>Backend API Team</p>
                </body>
                </html>
                "#,
                title, message
            ),
        )
        .with_html(true)
        .with_type(EmailType::Notification)
        .with_priority(EmailPriority::Normal)
    }
}

pub struct RabbitMQEmailService {
    smtp_transport: AsyncSmtpTransport<Tokio1Executor>,
    default_from_email: String,
    default_from_name: String,
    rabbitmq_producer: Arc<RabbitMQProducer>,
}

impl RabbitMQEmailService {
    pub fn new(settings: &Settings, rabbitmq_producer: Arc<RabbitMQProducer>) -> AppResult<Self> {
        let credentials = Credentials::new(
            settings.email.smtp_username.clone(),
            settings.email.smtp_password.clone(),
        );

        let smtp_transport = AsyncSmtpTransport::<Tokio1Executor>::relay(
            &settings.email.smtp_host,
        )?
        .credentials(credentials)
        .port(settings.email.smtp_port)
        .build();

        Ok(Self {
            smtp_transport,
            default_from_email: settings.email.from_email.clone(),
            default_from_name: settings.email.from_name.clone(),
            rabbitmq_producer,
        })
    }

    // Direct email sending (synchronous)
    pub async fn send_email_direct(&self, email: &EmailMessage) -> AppResult<()> {
        let from_email = email.from_email.as_ref().unwrap_or(&self.default_from_email);
        let from_name = email.from_name.as_ref().unwrap_or(&self.default_from_name);
        
        let from = format!("{} <{}>", from_name, from_email)
            .parse::<Mailbox>()
            .map_err(|e| AppError::Email(format!("Invalid from address: {}", e)))?;

        let to = email.to
            .parse::<Mailbox>()
            .map_err(|e| AppError::Email(format!("Invalid to address: {}", e)))?;

        let mut message_builder = Message::builder()
            .from(from)
            .to(to)
            .subject(&email.subject);

        // Add reply-to if specified
        if let Some(reply_to) = &email.reply_to {
            let reply_to_mailbox = reply_to
                .parse::<Mailbox>()
                .map_err(|e| AppError::Email(format!("Invalid reply-to address: {}", e)))?;
            message_builder = message_builder.reply_to(reply_to_mailbox);
        }

        let message = if email.is_html {
            message_builder
                .header(ContentType::TEXT_HTML)
                .body(email.body.clone())
        } else {
            message_builder
                .header(ContentType::TEXT_PLAIN)
                .body(email.body.clone())
        }
        .map_err(|e| AppError::Email(format!("Failed to build message: {}", e)))?;

        match self.smtp_transport.send(message).await {
            Ok(_) => {
                info!("Email {} sent successfully to {} (type: {:?})", 
                      email.id, email.to, email.email_type);
                Ok(())
            }
            Err(e) => {
                error!("Failed to send email {} to {}: {:?}", email.id, email.to, e);
                Err(AppError::Email(format!("Failed to send email: {}", e)))
            }
        }
    }

    // Queue email for asynchronous processing
    pub async fn queue_email(&self, email: EmailMessage) -> AppResult<()> {
        let routing_key = match email.priority {
            EmailPriority::Critical => "email.critical",
            EmailPriority::High => "email.high",
            EmailPriority::Normal => "email.normal",
            EmailPriority::Low => "email.low",
        };

        info!("Queuing email {} to {} with priority {:?}", 
              email.id, email.to, email.priority);

        self.rabbitmq_producer
            .publish_json(routing_key, &email)
            .await
            .map_err(|e| AppError::Email(format!("Failed to queue email: {}", e)))?;

        Ok(())
    }

    // Convenience methods for common email types
    pub async fn send_welcome_email(&self, to: String, name: String) -> AppResult<()> {
        let email = EmailMessage::welcome_email(to, name);
        self.queue_email(email).await
    }

    pub async fn send_password_reset_email(&self, to: String, reset_token: String) -> AppResult<()> {
        let email = EmailMessage::password_reset_email(to, reset_token);
        self.queue_email(email).await
    }

    pub async fn send_verification_email(&self, to: String, verification_link: String) -> AppResult<()> {
        let email = EmailMessage::verification_email(to, verification_link);
        self.queue_email(email).await
    }

    pub async fn send_notification_email(&self, to: String, title: String, message: String) -> AppResult<()> {
        let email = EmailMessage::notification_email(to, title, message);
        self.queue_email(email).await
    }

    // Send email immediately (bypass queue) - for critical emails
    pub async fn send_email_immediate(&self, email: EmailMessage) -> AppResult<()> {
        warn!("Sending email {} immediately (bypassing queue)", email.id);
        self.send_email_direct(&email).await
    }
}

// RabbitMQ Message Handler for Email Processing
pub struct EmailHandler {
    email_service: Arc<RabbitMQEmailService>,
}

impl EmailHandler {
    pub fn new(email_service: Arc<RabbitMQEmailService>) -> Self {
        Self { email_service }
    }
}

#[async_trait]
impl MessageHandler for EmailHandler {
    async fn handle(&self, message: QueueMessage) -> Result<()> {
        let email: EmailMessage = serde_json::from_value(message.payload)
            .map_err(|e| anyhow::anyhow!("Failed to deserialize email message: {}", e))?;

        info!("Processing email {} to {} (type: {:?}, priority: {:?})", 
              email.id, email.to, email.email_type, email.priority);

        // Add delay based on priority (simulate different processing speeds)
        match email.priority {
            EmailPriority::Critical => {
                // Process immediately
            }
            EmailPriority::High => {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
            EmailPriority::Normal => {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            }
            EmailPriority::Low => {
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            }
        }

        self.email_service
            .send_email_direct(&email)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to send email: {}", e))?;

        info!("Email {} processed successfully", email.id);
        Ok(())
    }
}

// Email metrics and monitoring
#[derive(Debug, Clone, Serialize)]
pub struct EmailMetrics {
    pub total_sent: u64,
    pub total_failed: u64,
    pub by_type: std::collections::HashMap<String, u64>,
    pub by_priority: std::collections::HashMap<String, u64>,
}

impl EmailMetrics {
    pub fn new() -> Self {
        Self {
            total_sent: 0,
            total_failed: 0,
            by_type: std::collections::HashMap::new(),
            by_priority: std::collections::HashMap::new(),
        }
    }

    pub fn record_sent(&mut self, email_type: &EmailType, priority: &EmailPriority) {
        self.total_sent += 1;
        
        let type_str = format!("{:?}", email_type);
        *self.by_type.entry(type_str).or_insert(0) += 1;
        
        let priority_str = format!("{:?}", priority);
        *self.by_priority.entry(priority_str).or_insert(0) += 1;
    }

    pub fn record_failed(&mut self, email_type: &EmailType, priority: &EmailPriority) {
        self.total_failed += 1;
        
        let type_str = format!("{:?}_failed", email_type);
        *self.by_type.entry(type_str).or_insert(0) += 1;
        
        let priority_str = format!("{:?}_failed", priority);
        *self.by_priority.entry(priority_str).or_insert(0) += 1;
    }
}