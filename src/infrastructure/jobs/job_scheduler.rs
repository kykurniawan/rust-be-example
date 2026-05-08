use tokio_cron_scheduler::{Job, JobScheduler};
use anyhow::Result;
use tracing::{info, error};

pub struct BackgroundJobScheduler {
    scheduler: JobScheduler,
}

impl BackgroundJobScheduler {
    pub async fn new() -> Result<Self> {
        let scheduler = JobScheduler::new().await?;
        Ok(Self { scheduler })
    }

    pub async fn start(&self) -> Result<()> {
        self.scheduler.start().await?;
        info!("Background job scheduler started");
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        self.scheduler.shutdown().await?;
        info!("Background job scheduler shutdown");
        Ok(())
    }

    pub async fn add_job<F>(&self, cron_expression: &str, job_fn: F) -> Result<uuid::Uuid>
    where
        F: Fn() -> Result<()> + Send + Sync + 'static + Clone,
    {
        let job = Job::new_async(cron_expression, move |_uuid, _l| {
            let job_fn = job_fn.clone();
            Box::pin(async move {
                if let Err(e) = job_fn() {
                    error!("Job execution failed: {:?}", e);
                }
            })
        })?;

        let job_id = self.scheduler.add(job).await?;
        info!("Added scheduled job with ID: {}", job_id);
        Ok(job_id)
    }

    pub async fn remove_job(&self, job_id: uuid::Uuid) -> Result<()> {
        self.scheduler.remove(&job_id).await?;
        info!("Removed job with ID: {}", job_id);
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub enum JobType {
    Email,
    Cleanup,
    Notification,
}

#[derive(Debug, Clone)]
pub struct JobPayload {
    pub job_type: JobType,
    pub data: serde_json::Value,
}

#[derive(Clone)]
pub struct JobQueue {
    sender: tokio::sync::mpsc::UnboundedSender<JobPayload>,
}

impl JobQueue {
    pub fn new() -> (Self, tokio::sync::mpsc::UnboundedReceiver<JobPayload>) {
        let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
        (Self { sender }, receiver)
    }

    pub fn enqueue(&self, job: JobPayload) -> Result<()> {
        self.sender.send(job)?;
        Ok(())
    }
}

pub struct JobWorker {
    receiver: tokio::sync::mpsc::UnboundedReceiver<JobPayload>,
}

impl JobWorker {
    pub fn new(receiver: tokio::sync::mpsc::UnboundedReceiver<JobPayload>) -> Self {
        Self { receiver }
    }

    pub async fn start<F>(mut self, handler: F)
    where
        F: Fn(JobPayload) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send>> + Send + Sync + 'static,
    {
        info!("Job worker started");
        while let Some(job) = self.receiver.recv().await {
            if let Err(e) = handler(job).await {
                error!("Job processing failed: {:?}", e);
            }
        }
        info!("Job worker stopped");
    }
}