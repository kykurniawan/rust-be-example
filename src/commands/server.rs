use crate::{
    application::auth::{AuthService, JwtService, RefreshTokenService, RefreshTokenCleanupService},
    config::{create_connection_pool, init_tracing, Settings},
    infrastructure::{
        repositories::{UserRepositoryImpl, RefreshTokenRepositoryImpl},
        jobs::{BackgroundJobScheduler, RefreshTokenJobs},
    },
    presentation::routes::create_routes,
};
use anyhow::Result;
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing::info;

pub async fn run_server() -> Result<()> {
    init_tracing();
    info!("Starting Backend API server...");

    let settings = Arc::new(Settings::load()?);
    info!("Configuration loaded successfully");

    let pool = create_connection_pool(&settings).await?;
    info!("Database connection pool created");

    let user_repository = Arc::new(UserRepositoryImpl::new(pool.clone()));
    let refresh_token_repository = Arc::new(RefreshTokenRepositoryImpl::new(pool.clone()));
    let jwt_service = Arc::new(JwtService::new(&settings));
    let refresh_token_service = Arc::new(RefreshTokenService::new(
        refresh_token_repository.clone(),
        &settings,
    ));
    let auth_service = Arc::new(AuthService::new(
        user_repository.clone(),
        jwt_service.clone(),
        refresh_token_service,
    ));

    // Initialize cleanup services and scheduled jobs
    let cleanup_service = Arc::new(RefreshTokenCleanupService::new(refresh_token_repository.clone()));
    let job_scheduler = Arc::new(BackgroundJobScheduler::new().await?);
    let refresh_token_jobs = RefreshTokenJobs::new(
        job_scheduler.clone(),
        cleanup_service,
    );

    // Start the job scheduler
    job_scheduler.start().await?;
    info!("Job scheduler started");

    // Schedule cleanup jobs
    refresh_token_jobs.schedule_cleanup_jobs().await?;
    info!("Refresh token cleanup jobs scheduled");

    let app = create_routes(
        auth_service,
        jwt_service,
        user_repository,
        settings.clone(),
    )
    .layer(
        ServiceBuilder::new()
            .layer(TraceLayer::new_for_http())
            .layer(CorsLayer::permissive()),
    );

    let listener = tokio::net::TcpListener::bind(format!(
        "{}:{}",
        settings.application.host, settings.application.port
    ))
    .await?;

    info!(
        "🚀 Server listening on {}:{}",
        settings.application.host, settings.application.port
    );
    info!("📖 API documentation available at /docs");
    info!("🔍 Health check available at /health");

    let shutdown_signal = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install CTRL+C signal handler");
        info!("Shutdown signal received");
    };

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal)
        .await?;

    info!("Server shutdown complete");
    Ok(())
}