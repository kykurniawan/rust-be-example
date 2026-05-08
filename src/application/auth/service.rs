use std::sync::Arc;
use uuid::Uuid;
use crate::{
    application::{
        auth::{JwtService, PasswordService, RefreshTokenService},
        dto::{AuthResponse, LoginRequest, LogoutRequest, RegisterRequest, RefreshTokenRequest, UserResponse},
        errors::{AppError, AppResult},
    },
    domain::{entities::User, repositories::UserRepository},
};

pub struct AuthService {
    user_repository: Arc<dyn UserRepository>,
    jwt_service: Arc<JwtService>,
    refresh_token_service: Arc<RefreshTokenService>,
}

impl AuthService {
    pub fn new(
        user_repository: Arc<dyn UserRepository>,
        jwt_service: Arc<JwtService>,
        refresh_token_service: Arc<RefreshTokenService>,
    ) -> Self {
        Self {
            user_repository,
            jwt_service,
            refresh_token_service,
        }
    }

    pub async fn register(&self, request: RegisterRequest, device_info: Option<String>) -> AppResult<AuthResponse> {
        // Validate email format
        if !self.is_valid_email(&request.email) {
            return Err(AppError::Validation("Invalid email format".to_string()));
        }

        // Validate password strength
        if request.password.len() < 8 {
            return Err(AppError::Validation(
                "Password must be at least 8 characters".to_string(),
            ));
        }

        // Check if user already exists
        if self.user_repository.exists_by_email(&request.email).await? {
            return Err(AppError::Conflict("User already exists".to_string()));
        }

        // Hash password
        let password_hash = PasswordService::hash_password(&request.password)?;

        // Create user
        let user = User::new(request.email.to_lowercase(), password_hash);
        let created_user = self.user_repository.create(&user).await?;

        // Generate access token
        let access_token = self.jwt_service.generate_access_token(
            created_user.id,
            &created_user.email,
        )?;

        // Generate refresh token
        let refresh_token = self.refresh_token_service.create_refresh_token(
            created_user.id,
            device_info,
        ).await?;

        Ok(AuthResponse {
            access_token,
            refresh_token: refresh_token.token,
            expires_in: self.jwt_service.get_access_token_expiry(),
            user: UserResponse {
                id: created_user.id.to_string(),
                email: created_user.email,
                email_verified_at: created_user.email_verified_at.map(|dt| dt.to_rfc3339()),
            },
        })
    }

    pub async fn login(&self, request: LoginRequest, device_info: Option<String>) -> AppResult<AuthResponse> {
        // Find user by email
        let user = self
            .user_repository
            .find_by_email(&request.email.to_lowercase())
            .await?
            .ok_or_else(|| AppError::Authentication("Invalid credentials".to_string()))?;

        // Check if user is not deleted
        if user.is_deleted() {
            return Err(AppError::Authentication("Account is deactivated".to_string()));
        }

        // Verify password
        if !PasswordService::verify_password(&request.password, &user.password)? {
            return Err(AppError::Authentication("Invalid credentials".to_string()));
        }

        // Generate access token
        let access_token = self.jwt_service.generate_access_token(user.id, &user.email)?;

        // Generate refresh token
        let refresh_token = self.refresh_token_service.create_refresh_token(
            user.id,
            device_info,
        ).await?;

        Ok(AuthResponse {
            access_token,
            refresh_token: refresh_token.token,
            expires_in: self.jwt_service.get_access_token_expiry(),
            user: UserResponse {
                id: user.id.to_string(),
                email: user.email,
                email_verified_at: user.email_verified_at.map(|dt| dt.to_rfc3339()),
            },
        })
    }

    pub async fn refresh_token(&self, request: RefreshTokenRequest, device_info: Option<String>) -> AppResult<AuthResponse> {
        // Validate and use refresh token
        let used_refresh_token = self
            .refresh_token_service
            .validate_and_use_token(&request.refresh_token)
            .await?;

        // Find user
        let user = self
            .user_repository
            .find_by_id(used_refresh_token.user_id)
            .await?
            .ok_or_else(|| AppError::Authentication("User not found".to_string()))?;

        // Check if user is not deleted
        if user.is_deleted() {
            return Err(AppError::Authentication("Account is deactivated".to_string()));
        }

        // Generate new access token
        let access_token = self.jwt_service.generate_access_token(user.id, &user.email)?;

        // Generate new refresh token with updated device info
        let new_refresh_token = self.refresh_token_service.create_refresh_token(
            user.id,
            device_info.or(used_refresh_token.device_info),
        ).await?;

        // Optionally revoke the old refresh token for security
        self.refresh_token_service.revoke_token(&request.refresh_token).await?;

        Ok(AuthResponse {
            access_token,
            refresh_token: new_refresh_token.token,
            expires_in: self.jwt_service.get_access_token_expiry(),
            user: UserResponse {
                id: user.id.to_string(),
                email: user.email,
                email_verified_at: user.email_verified_at.map(|dt| dt.to_rfc3339()),
            },
        })
    }

    pub async fn logout(&self, request: LogoutRequest) -> AppResult<()> {
        // Revoke the refresh token
        self.refresh_token_service.revoke_token(&request.refresh_token).await
    }

    pub async fn logout_all(&self, user_id: Uuid) -> AppResult<()> {
        // Revoke all refresh tokens for the user
        self.refresh_token_service.revoke_all_user_tokens(user_id).await
    }

    pub async fn get_user_by_id(&self, user_id: Uuid) -> AppResult<UserResponse> {
        let user = self
            .user_repository
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        if user.is_deleted() {
            return Err(AppError::NotFound("User not found".to_string()));
        }

        Ok(UserResponse {
            id: user.id.to_string(),
            email: user.email,
            email_verified_at: user.email_verified_at.map(|dt| dt.to_rfc3339()),
        })
    }

    fn is_valid_email(&self, email: &str) -> bool {
        email.contains('@') && email.contains('.') && email.len() > 5
    }
}