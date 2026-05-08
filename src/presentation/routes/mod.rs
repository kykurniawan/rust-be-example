pub mod auth;
pub mod docs;

use axum::Router;
use std::sync::Arc;
use crate::{
    application::auth::{AuthService, JwtService},
    infrastructure::repositories::UserRepositoryImpl,
    config::Settings,
};

pub fn create_routes(
    auth_service: Arc<AuthService>,
    jwt_service: Arc<JwtService>,
    user_repository: Arc<UserRepositoryImpl>,
    settings: Arc<Settings>,
) -> Router {
    let mut router = Router::new().nest(
        "/api/auth",
        auth::auth_routes(auth_service, jwt_service, user_repository),
    );

    // Add documentation routes only in development
    if settings.application.environment == "development" {
        tracing::info!("🚀 Registering documentation routes (environment: development)");
        router = router
            .nest("/docs", docs::docs_routes(settings));
    } else {
        tracing::info!("⚠️  Skipping documentation routes (environment: {})", settings.application.environment);
    }

    router
}