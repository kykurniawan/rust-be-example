use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{info, error};

use crate::infrastructure::queue::{RabbitMQProducer, MessageHandler, QueueMessage};
use super::{BackgroundJobScheduler, JobQueue, JobPayload, JobType};

#[derive(Debug, Serialize, Deserialize)]
pub struct DailyReportTask {
    pub date: chrono::NaiveDate,
    pub report_type: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CleanupTask {
    pub cleanup_type: String,
    pub older_than_days: u32,
}

pub struct HybridJobManager {
    cron_scheduler: BackgroundJobScheduler,
    rabbitmq_producer: Arc<RabbitMQProducer>,
    job_queue: JobQueue,
}

impl HybridJobManager {
    pub async fn new(rabbitmq_producer: RabbitMQProducer) -> Result<(Self, tokio::sync::mpsc::UnboundedReceiver<JobPayload>)> {
        let cron_scheduler = BackgroundJobScheduler::new().await?;
        let (job_queue, receiver) = JobQueue::new();
        
        let manager = Self {
            cron_scheduler,
            rabbitmq_producer: Arc::new(rabbitmq_producer),
            job_queue,
        };
        
        Ok((manager, receiver))
    }

    pub async fn start(&self) -> Result<()> {
        self.cron_scheduler.start().await?;
        self.setup_scheduled_jobs().await?;
        info!("Hybrid job manager started");
        Ok(())
    }

    async fn setup_scheduled_jobs(&self) -> Result<()> {
        let producer = Arc::clone(&self.rabbitmq_producer);
        
        // Daily report generation at 2 AM
        let daily_producer = producer.clone();
        self.cron_scheduler.add_job("0 2 * * *", move || {
            let producer = daily_producer.clone();
            tokio::spawn(async move {
                let task = DailyReportTask {
                    date: chrono::Utc::now().date_naive(),
                    report_type: "daily_summary".to_string(),
                };
                
                if let Err(e) = producer.publish_json("reports.daily", &task).await {
                    error!("Failed to schedule daily report: {:?}", e);
                } else {
                    info!("Daily report scheduled via RabbitMQ");
                }
            });
            Ok(())
        }).await?;

        // Weekly cleanup at Sunday 3 AM  
        let cleanup_producer = producer.clone();
        self.cron_scheduler.add_job("0 3 * * 0", move || {
            let producer = cleanup_producer.clone();
            tokio::spawn(async move {
                let task = CleanupTask {
                    cleanup_type: "expired_tokens".to_string(),
                    older_than_days: 7,
                };
                
                if let Err(e) = producer.publish_json("maintenance.cleanup", &task).await {
                    error!("Failed to schedule cleanup: {:?}", e);
                } else {
                    info!("Weekly cleanup scheduled via RabbitMQ");
                }
            });
            Ok(())
        }).await?;

        // Hourly health check - use in-memory queue for fast processing
        let job_queue = self.job_queue.clone();
        self.cron_scheduler.add_job("0 * * * *", move || {
            let queue = job_queue.clone();
            let payload = JobPayload {
                job_type: JobType::Notification,
                data: serde_json::json!({
                    "type": "health_check",
                    "timestamp": chrono::Utc::now()
                }),
            };
            
            if let Err(e) = queue.enqueue(payload) {
                error!("Failed to enqueue health check: {:?}", e);
            } else {
                info!("Health check enqueued");
            }
            Ok(())
        }).await?;

        Ok(())
    }

    // Immediate job enqueueing (for API-triggered tasks)
    pub async fn enqueue_immediate(&self, job_type: JobType, data: serde_json::Value) -> Result<()> {
        let payload = JobPayload { job_type, data };
        self.job_queue.enqueue(payload)?;
        Ok(())
    }

    // RabbitMQ job enqueueing (for persistent tasks)
    pub async fn enqueue_persistent<T: Serialize>(&self, routing_key: &str, data: &T) -> Result<()> {
        self.rabbitmq_producer.publish_json(routing_key, data).await
    }

    pub async fn shutdown(mut self) -> Result<()> {
        self.cron_scheduler.shutdown().await?;
        info!("Hybrid job manager shutdown");
        Ok(())
    }
}

// Message handlers for RabbitMQ tasks
pub struct ReportHandler;

#[async_trait::async_trait]
impl MessageHandler for ReportHandler {
    async fn handle(&self, message: QueueMessage) -> Result<()> {
        let report_task: DailyReportTask = serde_json::from_value(message.payload)?;
        
        info!("Generating {} report for {}", report_task.report_type, report_task.date);
        
        // Simulate report generation
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        
        // Here you would:
        // 1. Query database for data
        // 2. Generate report
        // 3. Save to file system or send via email
        // 4. Update report status in database
        
        info!("Report {} completed successfully", report_task.report_type);
        Ok(())
    }
}

pub struct CleanupHandler;

#[async_trait::async_trait]
impl MessageHandler for CleanupHandler {
    async fn handle(&self, message: QueueMessage) -> Result<()> {
        let cleanup_task: CleanupTask = serde_json::from_value(message.payload)?;
        
        info!("Starting {} cleanup for items older than {} days", 
              cleanup_task.cleanup_type, cleanup_task.older_than_days);
        
        // Simulate cleanup work
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        
        // Here you would:
        // 1. Query for expired items
        // 2. Delete or archive them
        // 3. Log cleanup results
        
        info!("Cleanup {} completed successfully", cleanup_task.cleanup_type);
        Ok(())
    }
}

// In-memory job handler for fast processing
pub async fn handle_immediate_job(job: JobPayload) -> Result<()> {
    match job.job_type {
        JobType::Notification => {
            if let Some(job_type) = job.data.get("type").and_then(|v| v.as_str()) {
                match job_type {
                    "health_check" => {
                        info!("Performing health check...");
                        // Quick health check logic
                        info!("Health check completed");
                    }
                    _ => {
                        info!("Processing notification: {:?}", job.data);
                    }
                }
            }
        }
        JobType::Email => {
            info!("Processing immediate email: {:?}", job.data);
            // Quick email processing
        }
        JobType::Cleanup => {
            info!("Processing immediate cleanup: {:?}", job.data);
            // Light cleanup tasks
        }
    }
    Ok(())
}