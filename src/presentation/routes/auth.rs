use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use crate::{
    application::auth::{AuthService, JwtService},
    infrastructure::repositories::UserRepositoryImpl,
    presentation::{handlers::auth, middlewares::{auth_middleware, device_info_middleware}},
};

pub fn auth_routes(
    auth_service: Arc<AuthService>,
    jwt_service: Arc<JwtService>,
    user_repository: Arc<UserRepositoryImpl>,
) -> Router {
    Router::new()
        .route("/register", post(auth::register))
        .route("/login", post(auth::login))
        .route("/refresh", post(auth::refresh_token))
        .route("/logout", post(auth::logout))
        .layer(middleware::from_fn(device_info_middleware))
        .route(
            "/me",
            get(auth::me).route_layer(middleware::from_fn_with_state(
                (jwt_service.clone(), user_repository.clone()),
                auth_middleware,
            )),
        )
        .route(
            "/logout-all",
            post(auth::logout_all).route_layer(middleware::from_fn_with_state(
                (jwt_service, user_repository),
                auth_middleware,
            )),
        )
        .with_state(auth_service)
}