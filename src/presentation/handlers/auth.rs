use axum::{extract::State, Extension, Json};
use std::sync::Arc;
use crate::{
    application::{
        auth::AuthService,
        dto::{AuthResponse, LoginRequest, LogoutRequest, RefreshTokenRequest, RegisterRequest, UserResponse},
        errors::AppResult,
    },
    presentation::middlewares::{AuthUser, DeviceInfo},
};

pub async fn register(
    State(auth_service): State<Arc<AuthService>>,
    Extension(device_info): Extension<DeviceInfo>,
    Json(request): Json<RegisterRequest>,
) -> AppResult<Json<AuthResponse>> {
    let response = auth_service.register(request, Some(device_info.to_string())).await?;
    Ok(Json(response))
}

pub async fn login(
    State(auth_service): State<Arc<AuthService>>,
    Extension(device_info): Extension<DeviceInfo>,
    Json(request): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let response = auth_service.login(request, Some(device_info.to_string())).await?;
    Ok(Json(response))
}

pub async fn refresh_token(
    State(auth_service): State<Arc<AuthService>>,
    Extension(device_info): Extension<DeviceInfo>,
    Json(request): Json<RefreshTokenRequest>,
) -> AppResult<Json<AuthResponse>> {
    let response = auth_service.refresh_token(request, Some(device_info.to_string())).await?;
    Ok(Json(response))
}

pub async fn me(
    State(auth_service): State<Arc<AuthService>>,
    Extension(auth_user): Extension<AuthUser>,
) -> AppResult<Json<UserResponse>> {
    let user = auth_service.get_user_by_id(auth_user.id).await?;
    Ok(Json(user))
}

pub async fn logout(
    State(auth_service): State<Arc<AuthService>>,
    Json(request): Json<LogoutRequest>,
) -> AppResult<Json<serde_json::Value>> {
    auth_service.logout(request).await?;
    Ok(Json(serde_json::json!({
        "message": "Logged out successfully"
    })))
}

pub async fn logout_all(
    State(auth_service): State<Arc<AuthService>>,
    Extension(auth_user): Extension<AuthUser>,
) -> AppResult<Json<serde_json::Value>> {
    auth_service.logout_all(auth_user.id).await?;
    Ok(Json(serde_json::json!({
        "message": "Logged out from all devices successfully"
    })))
}