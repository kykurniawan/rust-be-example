use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::{
    application::errors::AppResult,
    config::Settings,
};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // user id
    pub email: String,
    pub exp: i64,
    pub iat: i64,
}

pub struct JwtService {
    access_encoding_key: EncodingKey,
    access_decoding_key: DecodingKey,
    access_token_expiry: i64,
}

impl JwtService {
    pub fn new(settings: &Settings) -> Self {
        let access_encoding_key = EncodingKey::from_secret(
            settings.jwt.access_token_secret.as_ref()
        );
        let access_decoding_key = DecodingKey::from_secret(
            settings.jwt.access_token_secret.as_ref()
        );

        Self {
            access_encoding_key,
            access_decoding_key,
            access_token_expiry: settings.jwt.access_token_expiry,
        }
    }

    pub fn generate_access_token(&self, user_id: Uuid, email: &str) -> AppResult<String> {
        let now = Utc::now();
        let user_id_str = user_id.to_string();

        let claims = Claims {
            sub: user_id_str,
            email: email.to_string(),
            exp: (now + Duration::seconds(self.access_token_expiry)).timestamp(),
            iat: now.timestamp(),
        };

        let access_token = encode(
            &Header::default(),
            &claims,
            &self.access_encoding_key,
        )?;

        Ok(access_token)
    }

    pub fn get_access_token_expiry(&self) -> i64 {
        self.access_token_expiry
    }

    pub fn verify_access_token(&self, token: &str) -> AppResult<Claims> {
        let token_data = decode::<Claims>(
            token,
            &self.access_decoding_key,
            &Validation::default(),
        )?;

        Ok(token_data.claims)
    }
}