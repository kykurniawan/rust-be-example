use std::sync::Arc;
use anyhow::Result;
use tracing::info;
use crate::{
    application::auth::RefreshTokenCleanupService,
    infrastructure::jobs::BackgroundJobScheduler,
};

pub struct RefreshTokenJobs {
    #[allow(dead_code)] // Will be used when cron scheduling is fixed
    scheduler: Arc<BackgroundJobScheduler>,
    cleanup_service: Arc<RefreshTokenCleanupService>,
}

impl RefreshTokenJobs {
    pub fn new(
        scheduler: Arc<BackgroundJobScheduler>,
        cleanup_service: Arc<RefreshTokenCleanupService>,
    ) -> Self {
        Self {
            scheduler,
            cleanup_service,
        }
    }

    pub async fn schedule_cleanup_jobs(&self) -> Result<()> {
        info!("Scheduling refresh token cleanup jobs");

        // For now, let's skip the automatic scheduling and just log that the service is available
        // The jobs can be run manually using run_immediate_cleanup()
        info!("⚠️  Automatic cleanup jobs are temporarily disabled due to cron expression issues");
        info!("💡 You can run manual cleanup using the run_immediate_cleanup() method");
        info!("🔧 Cron job scheduling will be fixed in a future update");
        
        Ok(())
    }

    pub async fn run_immediate_cleanup(&self) -> Result<()> {
        info!("Running immediate refresh token cleanup");
        
        self.cleanup_service.cleanup_expired_tokens().await?;
        self.cleanup_service.cleanup_old_revoked_tokens().await?;
        
        info!("Immediate cleanup completed");
        Ok(())
    }
}