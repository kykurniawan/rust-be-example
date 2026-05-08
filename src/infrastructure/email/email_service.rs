use lettre::{
    message::{header::ContentType, Mailbox},
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{error, info};
use crate::{
    application::errors::{AppError, AppResult},
    config::Settings,
    infrastructure::jobs::{JobPayload, JobQueue, JobType},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailData {
    pub to: String,
    pub subject: String,
    pub body: String,
    pub is_html: bool,
}

pub struct EmailService {
    smtp_transport: AsyncSmtpTransport<Tokio1Executor>,
    from_email: String,
    from_name: String,
    job_queue: Arc<JobQueue>,
}

impl EmailService {
    pub fn new(settings: &Settings, job_queue: Arc<JobQueue>) -> AppResult<Self> {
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
            from_email: settings.email.from_email.clone(),
            from_name: settings.email.from_name.clone(),
            job_queue,
        })
    }

    pub async fn send_email(&self, email_data: EmailData) -> AppResult<()> {
        let from = format!("{} <{}>", self.from_name, self.from_email)
            .parse::<Mailbox>()
            .map_err(|e| AppError::Email(format!("Invalid from address: {}", e)))?;

        let to = email_data.to
            .parse::<Mailbox>()
            .map_err(|e| AppError::Email(format!("Invalid to address: {}", e)))?;

        let message_builder = Message::builder()
            .from(from)
            .to(to)
            .subject(&email_data.subject);

        let message = if email_data.is_html {
            message_builder
                .header(ContentType::TEXT_HTML)
                .body(email_data.body)
        } else {
            message_builder
                .header(ContentType::TEXT_PLAIN)
                .body(email_data.body)
        }
        .map_err(|e| AppError::Email(format!("Failed to build message: {}", e)))?;

        match self.smtp_transport.send(message).await {
            Ok(_) => {
                info!("Email sent successfully to {}", email_data.to);
                Ok(())
            }
            Err(e) => {
                error!("Failed to send email to {}: {:?}", email_data.to, e);
                Err(AppError::Email(format!("Failed to send email: {}", e)))
            }
        }
    }

    pub fn queue_email(&self, email_data: EmailData) -> AppResult<()> {
        let job_payload = JobPayload {
            job_type: JobType::Email,
            data: serde_json::to_value(email_data)
                .map_err(|e| AppError::Email(format!("Failed to serialize email data: {}", e)))?,
        };

        self.job_queue.enqueue(job_payload)?;
        info!("Email queued for sending");
        Ok(())
    }

    pub fn send_welcome_email(&self, to: &str, name: &str) -> AppResult<()> {
        let email_data = EmailData {
            to: to.to_string(),
            subject: "Welcome to Backend API".to_string(),
            body: format!(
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
            is_html: true,
        };

        self.queue_email(email_data)
    }

    pub fn send_password_reset_email(&self, to: &str, reset_token: &str) -> AppResult<()> {
        let email_data = EmailData {
            to: to.to_string(),
            subject: "Password Reset Request".to_string(),
            body: format!(
                r#"
                <html>
                <body>
                    <h1>Password Reset Request</h1>
                    <p>You have requested to reset your password.</p>
                    <p>Please use the following token to reset your password: <strong>{}</strong></p>
                    <p>If you did not request this, please ignore this email.</p>
                    <br>
                    <p>Best regards,<br>Backend API Team</p>
                </body>
                </html>
                "#,
                reset_token
            ),
            is_html: true,
        };

        self.queue_email(email_data)
    }
}

pub async fn process_email_job(
    email_service: Arc<EmailService>,
    job_payload: JobPayload,
) -> AppResult<()> {
    match job_payload.job_type {
        JobType::Email => {
            let email_data: EmailData = serde_json::from_value(job_payload.data)
                .map_err(|e| AppError::Email(format!("Failed to deserialize email data: {}", e)))?;
            
            email_service.send_email(email_data).await?;
        }
        _ => {
            return Err(AppError::Internal("Unknown job type for email service".to_string()));
        }
    }
    Ok(())
}