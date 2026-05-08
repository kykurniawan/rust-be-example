use axum::{
    extract::State,
    response::{Html, IntoResponse, Response},
    http::{header, StatusCode},
};
use std::sync::Arc;
use crate::config::Settings;

// Embed the OpenAPI specification at compile time
const OPENAPI_SPEC: &str = include_str!("../../../docs/api/openapi.yaml");

pub async fn swagger_ui(State(settings): State<Arc<Settings>>) -> Response {
    // Debug logging
    tracing::info!("Swagger UI requested. Environment: '{}'", settings.application.environment);
    
    // Only serve documentation in development environment
    if settings.application.environment != "development" {
        tracing::warn!("Swagger UI blocked: not in development mode (current: '{}')", settings.application.environment);
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    }

    tracing::info!("Serving Swagger UI with embedded assets from utoipa-swagger-ui");
    
    // Use the embedded Swagger UI HTML template from utoipa-swagger-ui
    let html = r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Backend API Documentation</title>
    <link rel="stylesheet" type="text/css" href="https://unpkg.com/swagger-ui-dist@5.9.0/swagger-ui.css" />
    <style>
        html {
            box-sizing: border-box;
            overflow: -moz-scrollbars-vertical;
            overflow-y: scroll;
        }
        *, *:before, *:after {
            box-sizing: inherit;
        }
        body {
            margin:0;
            background: #fafafa;
        }
    </style>
</head>
<body>
    <div id="swagger-ui"></div>
    <script src="https://unpkg.com/swagger-ui-dist@5.9.0/swagger-ui-bundle.js"></script>
    <script src="https://unpkg.com/swagger-ui-dist@5.9.0/swagger-ui-standalone-preset.js"></script>
    <script>
        window.onload = function() {
            const ui = SwaggerUIBundle({
                url: '/docs/openapi.yaml',
                dom_id: '#swagger-ui',
                deepLinking: true,
                presets: [
                    SwaggerUIBundle.presets.apis,
                    SwaggerUIStandalonePreset
                ],
                plugins: [
                    SwaggerUIBundle.plugins.DownloadUrl
                ],
                layout: "StandaloneLayout"
            });
        };
    </script>
</body>
</html>"#;
    
    Html(html).into_response()
}


pub async fn openapi_spec(State(settings): State<Arc<Settings>>) -> Response {
    // Only serve OpenAPI spec in development environment
    if settings.application.environment != "development" {
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    }

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/yaml")],
        OPENAPI_SPEC,
    )
        .into_response()
}

pub async fn docs_redirect(State(settings): State<Arc<Settings>>) -> Response {
    // Only serve in development environment
    if settings.application.environment != "development" {
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    }

    // Redirect /docs to /docs/ for cleaner URL handling
    (
        StatusCode::PERMANENT_REDIRECT,
        [(header::LOCATION, "/docs/")],
        "",
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ApplicationSettings, DatabaseSettings, JwtSettings, EmailSettings, RabbitMQSettings, S3Settings};

    fn create_test_settings(env: &str) -> Arc<Settings> {
        Arc::new(Settings {
            application: ApplicationSettings {
                host: "localhost".to_string(),
                port: 3000,
                environment: env.to_string(),
                timezone: "UTC".to_string(),
            },
            database: DatabaseSettings {
                host: "localhost".to_string(),
                port: 5432,
                username: "test".to_string(),
                password: "test".to_string(),
                database_name: "test".to_string(),
                max_connections: 10,
            },
            jwt: JwtSettings {
                access_token_secret: "test".to_string(),
                refresh_token_secret: "test".to_string(),
                access_token_expiry: 900,
                refresh_token_expiry: 604800,
            },
            email: EmailSettings {
                smtp_host: "localhost".to_string(),
                smtp_port: 587,
                smtp_username: "test".to_string(),
                smtp_password: "test".to_string(),
                from_email: "test@example.com".to_string(),
                from_name: "Test".to_string(),
            },
            rabbitmq: RabbitMQSettings {
                url: "amqp://localhost:5672".to_string(),
                exchange_name: "test".to_string(),
                dead_letter_exchange: "test_dlx".to_string(),
                prefetch_count: 10,
            },
            s3: S3Settings {
                endpoint: None,
                region: "us-east-1".to_string(),
                bucket_name: "test".to_string(),
                access_key: "test".to_string(),
                secret_key: "test".to_string(),
                force_path_style: false,
            },
        })
    }

    #[tokio::test]
    async fn test_swagger_ui_development() {
        let settings = create_test_settings("development");
        let _response = swagger_ui(State(settings)).await;
        // In a real test, you'd check the status code and content
        // For now, we just ensure it doesn't panic
    }

    #[tokio::test]
    async fn test_swagger_ui_production() {
        let settings = create_test_settings("production");
        let _response = swagger_ui(State(settings)).await;
        // In a real test, you'd assert this returns 404
    }

    #[test]
    fn test_openapi_spec_content() {
        assert!(!OPENAPI_SPEC.is_empty());
        assert!(OPENAPI_SPEC.contains("openapi: 3.0.3"));
        assert!(OPENAPI_SPEC.contains("Backend API"));
    }
}