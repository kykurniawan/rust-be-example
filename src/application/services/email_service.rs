use std::sync::Arc;
use crate::{
    application::errors::AppResult,
    infrastructure::email::{RabbitMQEmailService, EmailMessage, EmailType, EmailPriority},
};

/// Application layer email service that uses RabbitMQ for message processing
pub struct EmailApplicationService {
    rabbitmq_email_service: Arc<RabbitMQEmailService>,
}

impl EmailApplicationService {
    pub fn new(rabbitmq_email_service: Arc<RabbitMQEmailService>) -> Self {
        Self {
            rabbitmq_email_service,
        }
    }

    /// Send welcome email to new user
    pub async fn send_welcome_email(&self, user_email: &str, user_name: &str) -> AppResult<()> {
        self.rabbitmq_email_service
            .send_welcome_email(user_email.to_string(), user_name.to_string())
            .await
    }

    /// Send password reset email
    pub async fn send_password_reset_email(&self, user_email: &str, reset_token: &str) -> AppResult<()> {
        self.rabbitmq_email_service
            .send_password_reset_email(user_email.to_string(), reset_token.to_string())
            .await
    }

    /// Send email verification email
    pub async fn send_verification_email(&self, user_email: &str, verification_link: &str) -> AppResult<()> {
        self.rabbitmq_email_service
            .send_verification_email(user_email.to_string(), verification_link.to_string())
            .await
    }

    /// Send general notification email
    pub async fn send_notification(&self, user_email: &str, title: &str, message: &str) -> AppResult<()> {
        self.rabbitmq_email_service
            .send_notification_email(user_email.to_string(), title.to_string(), message.to_string())
            .await
    }

    /// Send custom email with full control
    pub async fn send_custom_email(
        &self,
        to: &str,
        subject: &str,
        body: &str,
        is_html: bool,
        priority: EmailPriority,
        email_type: EmailType,
    ) -> AppResult<()> {
        let email = EmailMessage::new(to.to_string(), subject.to_string(), body.to_string())
            .with_html(is_html)
            .with_priority(priority)
            .with_type(email_type);

        self.rabbitmq_email_service.queue_email(email).await
    }

    /// Send critical email immediately (bypass queue)
    pub async fn send_critical_email_immediate(
        &self,
        to: &str,
        subject: &str,
        body: &str,
        is_html: bool,
    ) -> AppResult<()> {
        let email = EmailMessage::new(to.to_string(), subject.to_string(), body.to_string())
            .with_html(is_html)
            .with_priority(EmailPriority::Critical)
            .with_type(EmailType::System);

        self.rabbitmq_email_service.send_email_immediate(email).await
    }

    /// Send bulk emails (useful for newsletters, marketing)
    pub async fn send_bulk_notification(
        &self,
        recipients: Vec<&str>,
        subject: &str,
        body: &str,
        is_html: bool,
    ) -> AppResult<Vec<String>> {
        let mut message_ids = Vec::new();

        for recipient in recipients {
            let email = EmailMessage::new(
                recipient.to_string(),
                subject.to_string(),
                body.to_string(),
            )
            .with_html(is_html)
            .with_priority(EmailPriority::Low) // Bulk emails are low priority
            .with_type(EmailType::Marketing);

            message_ids.push(email.id.clone());
            self.rabbitmq_email_service.queue_email(email).await?;
        }

        Ok(message_ids)
    }
}