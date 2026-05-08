use bcrypt::{hash, verify, DEFAULT_COST};
use crate::application::errors::{AppError, AppResult};

pub struct PasswordService;

impl PasswordService {
    pub fn hash_password(password: &str) -> AppResult<String> {
        hash(password, DEFAULT_COST).map_err(AppError::from)
    }

    pub fn verify_password(password: &str, hash: &str) -> AppResult<bool> {
        verify(password, hash).map_err(AppError::from)
    }
}