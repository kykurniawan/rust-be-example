use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;
use crate::{
    application::errors::AppResult,
    domain::{entities::RefreshToken, repositories::RefreshTokenRepository},
};

// Temporary implementation to allow compilation without the actual database table
// In production, this should be replaced with proper sqlx queries after running migrations

pub struct RefreshTokenRepositoryImpl {
    pool: PgPool,
}

impl RefreshTokenRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RefreshTokenRepository for RefreshTokenRepositoryImpl {
    async fn create(&self, refresh_token: &RefreshToken) -> AppResult<RefreshToken> {
        let row = sqlx::query_as::<_, RefreshToken>(
            r#"
            INSERT INTO refresh_tokens (id, token, user_id, expires_at, created_at, last_used_at, revoked_at, device_info)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING id, token, user_id, expires_at, created_at, last_used_at, revoked_at, device_info
            "#,
        )
        .bind(refresh_token.id)
        .bind(&refresh_token.token)
        .bind(refresh_token.user_id)
        .bind(refresh_token.expires_at)
        .bind(refresh_token.created_at)
        .bind(refresh_token.last_used_at)
        .bind(refresh_token.revoked_at)
        .bind(&refresh_token.device_info)
        .fetch_one(&self.pool)
        .await?;

        Ok(row)
    }

    async fn find_by_token(&self, token: &str) -> AppResult<Option<RefreshToken>> {
        let row = sqlx::query_as::<_, RefreshToken>(
            r#"
            SELECT id, token, user_id, expires_at, created_at, last_used_at, revoked_at, device_info
            FROM refresh_tokens
            WHERE token = $1
            "#,
        )
        .bind(token)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row)
    }

    async fn find_by_user_id(&self, user_id: Uuid) -> AppResult<Vec<RefreshToken>> {
        let rows = sqlx::query_as::<_, RefreshToken>(
            r#"
            SELECT id, token, user_id, expires_at, created_at, last_used_at, revoked_at, device_info
            FROM refresh_tokens
            WHERE user_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    async fn update(&self, refresh_token: &RefreshToken) -> AppResult<RefreshToken> {
        let row = sqlx::query_as::<_, RefreshToken>(
            r#"
            UPDATE refresh_tokens
            SET last_used_at = $2, revoked_at = $3, device_info = $4
            WHERE id = $1
            RETURNING id, token, user_id, expires_at, created_at, last_used_at, revoked_at, device_info
            "#,
        )
        .bind(refresh_token.id)
        .bind(refresh_token.last_used_at)
        .bind(refresh_token.revoked_at)
        .bind(&refresh_token.device_info)
        .fetch_one(&self.pool)
        .await?;

        Ok(row)
    }

    async fn revoke_by_token(&self, token: &str) -> AppResult<()> {
        sqlx::query(
            r#"
            UPDATE refresh_tokens
            SET revoked_at = NOW()
            WHERE token = $1 AND revoked_at IS NULL
            "#,
        )
        .bind(token)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn revoke_all_by_user_id(&self, user_id: Uuid) -> AppResult<()> {
        sqlx::query(
            r#"
            UPDATE refresh_tokens
            SET revoked_at = NOW()
            WHERE user_id = $1 AND revoked_at IS NULL
            "#,
        )
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete_expired(&self, before: DateTime<Utc>) -> AppResult<u64> {
        let result = sqlx::query(
            r#"
            DELETE FROM refresh_tokens
            WHERE expires_at < $1 OR revoked_at < $1
            "#,
        )
        .bind(before)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }

    async fn delete_by_user_id(&self, user_id: Uuid) -> AppResult<()> {
        sqlx::query(
            r#"
            DELETE FROM refresh_tokens
            WHERE user_id = $1
            "#,
        )
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}