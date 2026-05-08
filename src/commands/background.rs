use crate::{
    config::{init_tracing, Settings},
    infrastructure::jobs::BackgroundJobScheduler,
};
use anyhow::Result;
use tracing::info;

pub async fn run_background() -> Result<()> {
    init_tracing();
    info!("Starting background job scheduler...");

    let _settings = Settings::load()?;
    info!("Configuration loaded successfully");

    let mut job_scheduler = BackgroundJobScheduler::new().await?;
    job_scheduler.start().await?;
    info!("Background job scheduler started");

    let shutdown_signal = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install CTRL+C signal handler");
        info!("Shutdown signal received");
    };

    shutdown_signal.await;

    job_scheduler.shutdown().await?;
    info!("Background job scheduler shutdown complete");

    Ok(())
}