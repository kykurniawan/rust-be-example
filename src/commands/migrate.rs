use crate::config::{create_connection_pool, init_tracing, run_migrations, Settings};
use anyhow::Result;
use tracing::info;

pub async fn run_migrate() -> Result<()> {
    init_tracing();
    info!("Starting database migration...");

    let settings = Settings::load()?;
    info!("Configuration loaded successfully");

    let pool = create_connection_pool(&settings).await?;
    info!("Database connection pool created");

    run_migrations(&pool).await?;
    info!("Database migrations completed successfully");

    Ok(())
}