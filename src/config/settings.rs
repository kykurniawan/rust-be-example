use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    pub database: DatabaseSettings,
    pub application: ApplicationSettings,
    pub jwt: JwtSettings,
    pub email: EmailSettings,
    pub rabbitmq: RabbitMQSettings,
    pub s3: S3Settings,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseSettings {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database_name: String,
    pub max_connections: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ApplicationSettings {
    pub host: String,
    pub port: u16,
    pub environment: String,
    pub timezone: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct JwtSettings {
    pub access_token_secret: String,
    pub refresh_token_secret: String,
    pub access_token_expiry: i64,
    pub refresh_token_expiry: i64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct EmailSettings {
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_username: String,
    pub smtp_password: String,
    pub from_email: String,
    pub from_name: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RabbitMQSettings {
    pub url: String,
    pub exchange_name: String,
    pub dead_letter_exchange: String,
    pub prefetch_count: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct S3Settings {
    pub endpoint: Option<String>,
    pub region: String,
    pub bucket_name: String,
    pub access_key: String,
    pub secret_key: String,
    pub force_path_style: bool,
}

impl DatabaseSettings {
    pub fn connection_string(&self) -> String {
        format!(
            "postgres://{}:{}@{}:{}/{}",
            self.username, self.password, self.host, self.port, self.database_name
        )
    }
}

impl Settings {
    pub fn load() -> Result<Self, anyhow::Error> {
        dotenv::dotenv().ok();
        
        let settings = Self {
            database: DatabaseSettings {
                host: std::env::var("DATABASE_HOST").unwrap_or_else(|_| "localhost".to_string()),
                port: std::env::var("DATABASE_PORT")
                    .unwrap_or_else(|_| "5432".to_string())
                    .parse()
                    .expect("DATABASE_PORT must be a valid number"),
                username: std::env::var("DATABASE_USERNAME")
                    .expect("DATABASE_USERNAME must be set"),
                password: std::env::var("DATABASE_PASSWORD")
                    .expect("DATABASE_PASSWORD must be set"),
                database_name: std::env::var("DATABASE_NAME")
                    .expect("DATABASE_NAME must be set"),
                max_connections: std::env::var("DATABASE_MAX_CONNECTIONS")
                    .unwrap_or_else(|_| "10".to_string())
                    .parse()
                    .expect("DATABASE_MAX_CONNECTIONS must be a valid number"),
            },
            application: ApplicationSettings {
                host: std::env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
                port: std::env::var("APP_PORT")
                    .unwrap_or_else(|_| "3000".to_string())
                    .parse()
                    .expect("APP_PORT must be a valid number"),
                environment: std::env::var("APP_ENV")
                    .unwrap_or_else(|_| "development".to_string()),
                timezone: std::env::var("APP_TIMEZONE")
                    .unwrap_or_else(|_| "UTC".to_string()),
            },
            jwt: JwtSettings {
                access_token_secret: std::env::var("JWT_ACCESS_TOKEN_SECRET")
                    .expect("JWT_ACCESS_TOKEN_SECRET must be set"),
                refresh_token_secret: std::env::var("JWT_REFRESH_TOKEN_SECRET")
                    .expect("JWT_REFRESH_TOKEN_SECRET must be set"),
                access_token_expiry: std::env::var("JWT_ACCESS_TOKEN_EXPIRY")
                    .unwrap_or_else(|_| "900".to_string()) // 15 minutes
                    .parse()
                    .expect("JWT_ACCESS_TOKEN_EXPIRY must be a valid number"),
                refresh_token_expiry: std::env::var("JWT_REFRESH_TOKEN_EXPIRY")
                    .unwrap_or_else(|_| "604800".to_string()) // 7 days
                    .parse()
                    .expect("JWT_REFRESH_TOKEN_EXPIRY must be a valid number"),
            },
            email: EmailSettings {
                smtp_host: std::env::var("SMTP_HOST")
                    .expect("SMTP_HOST must be set"),
                smtp_port: std::env::var("SMTP_PORT")
                    .unwrap_or_else(|_| "587".to_string())
                    .parse()
                    .expect("SMTP_PORT must be a valid number"),
                smtp_username: std::env::var("SMTP_USERNAME")
                    .expect("SMTP_USERNAME must be set"),
                smtp_password: std::env::var("SMTP_PASSWORD")
                    .expect("SMTP_PASSWORD must be set"),
                from_email: std::env::var("FROM_EMAIL")
                    .expect("FROM_EMAIL must be set"),
                from_name: std::env::var("FROM_NAME")
                    .unwrap_or_else(|_| "Backend API".to_string()),
            },
            rabbitmq: RabbitMQSettings {
                url: std::env::var("RABBITMQ_URL")
                    .unwrap_or_else(|_| "amqp://localhost:5672".to_string()),
                exchange_name: std::env::var("RABBITMQ_EXCHANGE_NAME")
                    .unwrap_or_else(|_| "main_exchange".to_string()),
                dead_letter_exchange: std::env::var("RABBITMQ_DLX_EXCHANGE_NAME")
                    .unwrap_or_else(|_| "dlx_exchange".to_string()),
                prefetch_count: std::env::var("RABBITMQ_PREFETCH_COUNT")
                    .unwrap_or_else(|_| "10".to_string())
                    .parse()
                    .expect("RABBITMQ_PREFETCH_COUNT must be a valid number"),
            },
            s3: S3Settings {
                endpoint: std::env::var("S3_ENDPOINT").ok(),
                region: std::env::var("S3_REGION")
                    .unwrap_or_else(|_| "us-east-1".to_string()),
                bucket_name: std::env::var("S3_BUCKET_NAME")
                    .expect("S3_BUCKET_NAME must be set"),
                access_key: std::env::var("S3_ACCESS_KEY")
                    .expect("S3_ACCESS_KEY must be set"),
                secret_key: std::env::var("S3_SECRET_KEY")
                    .expect("S3_SECRET_KEY must be set"),
                force_path_style: std::env::var("S3_FORCE_PATH_STYLE")
                    .unwrap_or_else(|_| "false".to_string())
                    .parse()
                    .expect("S3_FORCE_PATH_STYLE must be a valid boolean"),
            },
        };

        Ok(settings)
    }
}