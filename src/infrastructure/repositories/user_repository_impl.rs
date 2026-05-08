use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;
use crate::{
    application::errors::AppResult,
    domain::{entities::User, repositories::UserRepository},
};

pub struct UserRepositoryImpl {
    #[allow(dead_code)]
    pool: PgPool,
}

impl UserRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for UserRepositoryImpl {
    async fn create(&self, user: &User) -> AppResult<User> {
        let row = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (id, email, password, email_verified_at, created_at, updated_at, deleted_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id, email, password, email_verified_at, created_at, updated_at, deleted_at
            "#,
            user.id,
            user.email,
            user.password,
            user.email_verified_at,
            user.created_at,
            user.updated_at,
            user.deleted_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(row)
    }

    async fn find_by_id(&self, id: Uuid) -> AppResult<Option<User>> {
        let row = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, password, email_verified_at, created_at, updated_at, deleted_at
            FROM users
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row)
    }

    async fn find_by_email(&self, email: &str) -> AppResult<Option<User>> {
        let row = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, password, email_verified_at, created_at, updated_at, deleted_at
            FROM users
            WHERE LOWER(email) = LOWER($1) AND deleted_at IS NULL
            "#,
            email
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row)
    }

    async fn update(&self, user: &User) -> AppResult<User> {
        let row = sqlx::query_as!(
            User,
            r#"
            UPDATE users
            SET email = $2, password = $3, email_verified_at = $4, updated_at = NOW()
            WHERE id = $1 AND deleted_at IS NULL
            RETURNING id, email, password, email_verified_at, created_at, updated_at, deleted_at
            "#,
            user.id,
            user.email,
            user.password,
            user.email_verified_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(row)
    }

    async fn delete(&self, id: Uuid) -> AppResult<()> {
        sqlx::query!(
            r#"
            UPDATE users
            SET deleted_at = NOW(), updated_at = NOW()
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn exists_by_email(&self, email: &str) -> AppResult<bool> {
        let count = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as count
            FROM users
            WHERE LOWER(email) = LOWER($1) AND deleted_at IS NULL
            "#,
            email
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(count.unwrap_or(0) > 0)
    }
}