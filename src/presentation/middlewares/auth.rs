use axum::{
    extract::{Request, State},
    http::header::AUTHORIZATION,
    middleware::Next,
    response::Response,
};
use std::sync::Arc;
use uuid::Uuid;
use crate::{
    application::{auth::JwtService, errors::AppError},
    domain::repositories::UserRepository,
    infrastructure::repositories::UserRepositoryImpl,
};

#[derive(Clone)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
}

pub async fn auth_middleware(
    State((jwt_service, user_repository)): State<(Arc<JwtService>, Arc<UserRepositoryImpl>)>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let auth_header = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|header| header.to_str().ok())
        .ok_or_else(|| AppError::Authentication("Missing authorization header".to_string()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Authentication("Invalid authorization header format".to_string()))?;

    let claims = jwt_service.verify_access_token(token)?;
    
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Authentication("Invalid user ID in token".to_string()))?;

    // Verify user still exists and is active
    let user = user_repository
        .find_by_id(user_id)
        .await?
        .ok_or_else(|| AppError::Authentication("User not found".to_string()))?;

    if user.is_deleted() {
        return Err(AppError::Authentication("User account is deactivated".to_string()));
    }

    // Add user info to request extensions
    let auth_user = AuthUser {
        id: user.id,
        email: user.email,
    };
    request.extensions_mut().insert(auth_user);

    Ok(next.run(request).await)
}

pub async fn optional_auth_middleware(
    State((jwt_service, user_repository)): State<(Arc<JwtService>, Arc<UserRepositoryImpl>)>,
    mut request: Request,
    next: Next,
) -> Response {
    if let Some(auth_header) = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|header| header.to_str().ok())
    {
        if let Some(token) = auth_header.strip_prefix("Bearer ") {
            if let Ok(claims) = jwt_service.verify_access_token(token) {
                if let Ok(user_id) = Uuid::parse_str(&claims.sub) {
                    if let Ok(Some(user)) = user_repository.find_by_id(user_id).await {
                        if !user.is_deleted() {
                            let auth_user = AuthUser {
                                id: user.id,
                                email: user.email,
                            };
                            request.extensions_mut().insert(auth_user);
                        }
                    }
                }
            }
        }
    }

    next.run(request).await
}