use std::sync::Arc;
use chrono::{Duration, Utc};
use tracing::{info, error};
use crate::{
    application::errors::AppResult,
    domain::repositories::RefreshTokenRepository,
};

pub struct RefreshTokenCleanupService {
    repository: Arc<dyn RefreshTokenRepository>,
}

impl RefreshTokenCleanupService {
    pub fn new(repository: Arc<dyn RefreshTokenRepository>) -> Self {
        Self { repository }
    }

    pub async fn cleanup_expired_tokens(&self) -> AppResult<()> {
        info!("Starting refresh token cleanup job");
        
        // Delete tokens that expired more than 7 days ago
        // This gives a grace period for any ongoing operations
        let cutoff_time = Utc::now() - Duration::days(7);
        
        match self.repository.delete_expired(cutoff_time).await {
            Ok(deleted_count) => {
                if deleted_count > 0 {
                    info!("Cleanup completed: removed {} expired refresh tokens", deleted_count);
                } else {
                    info!("Cleanup completed: no expired tokens to remove");
                }
            }
            Err(e) => {
                error!("Failed to cleanup expired refresh tokens: {:?}", e);
                return Err(e);
            }
        }

        Ok(())
    }

    pub async fn cleanup_old_revoked_tokens(&self) -> AppResult<()> {
        info!("Starting cleanup of old revoked refresh tokens");
        
        // Delete revoked tokens that are older than 30 days
        // Keep them for some time for audit purposes
        let cutoff_time = Utc::now() - Duration::days(30);
        
        match self.repository.delete_expired(cutoff_time).await {
            Ok(deleted_count) => {
                if deleted_count > 0 {
                    info!("Revoked token cleanup completed: removed {} old revoked tokens", deleted_count);
                } else {
                    info!("Revoked token cleanup completed: no old revoked tokens to remove");
                }
            }
            Err(e) => {
                error!("Failed to cleanup old revoked refresh tokens: {:?}", e);
                return Err(e);
            }
        }

        Ok(())
    }

    pub async fn get_token_statistics(&self) -> AppResult<TokenStatistics> {
        // This would require additional repository methods to get statistics
        // For now, returning a simple struct
        Ok(TokenStatistics {
            total_tokens: 0,
            active_tokens: 0,
            expired_tokens: 0,
            revoked_tokens: 0,
        })
    }
}

#[derive(Debug)]
pub struct TokenStatistics {
    pub total_tokens: u64,
    pub active_tokens: u64,
    pub expired_tokens: u64,
    pub revoked_tokens: u64,
}