use axum::{
    routing::get,
    Router,
};
use utoipa_swagger_ui::SwaggerUi;
use std::sync::Arc;
use crate::{
    config::Settings,
    presentation::handlers::docs,
};

pub fn docs_routes(settings: Arc<Settings>) -> Router {
    // Only create routes if we're in development environment
    if settings.application.environment == "development" {
        let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .nest("/api/v1/todos", todo::router())
        .split_for_parts();

        Router::new()
            .merge(SwaggerUi::new("/docs").url("/openapi.json", api.clone()))
    } else {
        // Return empty router for production
        Router::new()
    }
}

pub fn docs_redirect_route(settings: Arc<Settings>) -> Router {
    // Handle redirect from /docs to /docs/
    if settings.application.environment == "development" {
        Router::new()
            .route("/docs", get(docs::docs_redirect))
            .with_state(settings)
    } else {
        Router::new()
    }
}