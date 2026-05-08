use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;
use crate::{domain::entities::RefreshToken, application::errors::AppResult};

#[async_trait]
pub trait RefreshTokenRepository: Send + Sync {
    async fn create(&self, refresh_token: &RefreshToken) -> AppResult<RefreshToken>;
    async fn find_by_token(&self, token: &str) -> AppResult<Option<RefreshToken>>;
    async fn find_by_user_id(&self, user_id: Uuid) -> AppResult<Vec<RefreshToken>>;
    async fn update(&self, refresh_token: &RefreshToken) -> AppResult<RefreshToken>;
    async fn revoke_by_token(&self, token: &str) -> AppResult<()>;
    async fn revoke_all_by_user_id(&self, user_id: Uuid) -> AppResult<()>;
    async fn delete_expired(&self, before: DateTime<Utc>) -> AppResult<u64>;
    async fn delete_by_user_id(&self, user_id: Uuid) -> AppResult<()>;
}