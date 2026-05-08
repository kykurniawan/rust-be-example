use std::sync::Arc;
use chrono::{Duration, Utc};
use rand::Rng;
use uuid::Uuid;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use crate::{
    application::errors::{AppError, AppResult},
    config::Settings,
    domain::{entities::RefreshToken, repositories::RefreshTokenRepository},
};

pub struct RefreshTokenService {
    repository: Arc<dyn RefreshTokenRepository>,
    expiry_duration: i64,
}

impl RefreshTokenService {
    pub fn new(
        repository: Arc<dyn RefreshTokenRepository>,
        settings: &Settings,
    ) -> Self {
        Self {
            repository,
            expiry_duration: settings.jwt.refresh_token_expiry,
        }
    }

    pub fn generate_token() -> String {
        let mut rng = rand::thread_rng();
        let bytes: Vec<u8> = (0..32).map(|_| rng.gen()).collect();
        URL_SAFE_NO_PAD.encode(&bytes)
    }

    pub async fn create_refresh_token(
        &self,
        user_id: Uuid,
        device_info: Option<String>,
    ) -> AppResult<RefreshToken> {
        let token = Self::generate_token();
        let expires_at = Utc::now() + Duration::seconds(self.expiry_duration);
        
        let refresh_token = RefreshToken::new(token, user_id, expires_at, device_info);
        
        self.repository.create(&refresh_token).await
    }

    pub async fn validate_and_use_token(&self, token: &str) -> AppResult<RefreshToken> {
        let mut refresh_token = self
            .repository
            .find_by_token(token)
            .await?
            .ok_or_else(|| AppError::Authentication("Invalid refresh token".to_string()))?;

        if !refresh_token.is_valid() {
            return Err(AppError::Authentication("Refresh token is expired or revoked".to_string()));
        }

        refresh_token.mark_as_used();
        self.repository.update(&refresh_token).await
    }

    pub async fn revoke_token(&self, token: &str) -> AppResult<()> {
        self.repository.revoke_by_token(token).await
    }

    pub async fn revoke_all_user_tokens(&self, user_id: Uuid) -> AppResult<()> {
        self.repository.revoke_all_by_user_id(user_id).await
    }

    pub async fn get_user_tokens(&self, user_id: Uuid) -> AppResult<Vec<RefreshToken>> {
        self.repository.find_by_user_id(user_id).await
    }

    pub async fn cleanup_expired_tokens(&self) -> AppResult<u64> {
        let cutoff_time = Utc::now() - Duration::days(7);
        self.repository.delete_expired(cutoff_time).await
    }

    pub async fn delete_user_tokens(&self, user_id: Uuid) -> AppResult<()> {
        self.repository.delete_by_user_id(user_id).await
    }
}