use sqlx::{PgPool, postgres::PgPoolOptions};
use anyhow::Result;
use crate::config::Settings;

pub async fn create_connection_pool(settings: &Settings) -> Result<PgPool> {
    let connection_string = settings.database.connection_string();
    
    let pool = PgPoolOptions::new()
        .max_connections(settings.database.max_connections)
        .connect(&connection_string)
        .await?;

    Ok(pool)
}

pub async fn run_migrations(pool: &PgPool) -> Result<()> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await?;
    
    Ok(())
}