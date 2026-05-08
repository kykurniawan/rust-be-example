use crate::{
    config::{init_tracing, Settings},
    infrastructure::{
        email::{process_email_job, EmailService},
        jobs::{JobQueue, JobWorker},
    },
};
use anyhow::Result;
use std::sync::Arc;
use tracing::info;

pub async fn run_worker() -> Result<()> {
    init_tracing();
    info!("Starting job worker...");

    let settings = Settings::load()?;
    info!("Configuration loaded successfully");


    let (job_queue, job_receiver) = JobQueue::new();
    let job_queue = Arc::new(job_queue);

    let email_service = Arc::new(EmailService::new(&settings, job_queue.clone())?);
    info!("Email service initialized");

    let email_service_worker = email_service.clone();
    let job_worker = JobWorker::new(job_receiver);
    
    info!("Job worker started and waiting for jobs...");
    
    job_worker
        .start(move |job_payload| {
            let email_service = email_service_worker.clone();
            Box::pin(async move {
                process_email_job(email_service, job_payload).await.map_err(|e| anyhow::anyhow!(e))
            })
        })
        .await;

    info!("Job worker shutdown complete");
    Ok(())
}