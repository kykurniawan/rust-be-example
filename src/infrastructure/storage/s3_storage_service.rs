use async_trait::async_trait;
use aws_config::{BehaviorVersion, Region};
use aws_sdk_s3::{
    config::{Credentials, SharedCredentialsProvider},
    primitives::ByteStream,
    Client, Config,
};
use thiserror::Error;
use uuid::Uuid;

use super::{FileUploadRequest, FileUploadResponse, StorageService};

#[derive(Error, Debug)]
pub enum S3StorageError {
    #[error("S3 operation failed: {0}")]
    S3Error(String),
    #[error("Configuration error: {0}")]
    ConfigError(String),
    #[error("Invalid content type: {0}")]
    InvalidContentType(String),
}

#[derive(Debug, Clone)]
pub struct S3Config {
    pub endpoint: Option<String>,
    pub region: String,
    pub bucket_name: String,
    pub access_key: String,
    pub secret_key: String,
    pub force_path_style: bool,
}

impl S3Config {
    pub fn new(
        bucket_name: String,
        access_key: String,
        secret_key: String,
        region: String,
    ) -> Self {
        Self {
            endpoint: None,
            region,
            bucket_name,
            access_key,
            secret_key,
            force_path_style: false,
        }
    }

    pub fn with_endpoint(mut self, endpoint: String) -> Self {
        self.endpoint = Some(endpoint);
        self.force_path_style = true; // Usually needed for MinIO and other S3-compatible services
        self
    }

    pub fn with_force_path_style(mut self, force_path_style: bool) -> Self {
        self.force_path_style = force_path_style;
        self
    }

    pub fn from_settings(settings: &crate::config::S3Settings) -> Self {
        let mut config = Self::new(
            settings.bucket_name.clone(),
            settings.access_key.clone(),
            settings.secret_key.clone(),
            settings.region.clone(),
        );

        if let Some(endpoint) = &settings.endpoint {
            config = config.with_endpoint(endpoint.clone());
        }

        config.with_force_path_style(settings.force_path_style)
    }
}

#[derive(Debug)]
pub struct S3StorageService {
    client: Client,
    bucket_name: String,
    endpoint: Option<String>,
    force_path_style: bool,
}

impl S3StorageService {
    pub async fn new(config: S3Config) -> Result<Self, S3StorageError> {
        let credentials = Credentials::new(
            config.access_key.clone(),
            config.secret_key.clone(),
            None,
            None,
            "s3-storage-service",
        );

        let credentials_provider = SharedCredentialsProvider::new(credentials);

        let mut s3_config_builder = Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new(config.region))
            .credentials_provider(credentials_provider)
            .force_path_style(config.force_path_style);

        if let Some(endpoint) = &config.endpoint {
            s3_config_builder = s3_config_builder.endpoint_url(endpoint);
        }

        let s3_config = s3_config_builder.build();
        let client = Client::from_conf(s3_config);

        Ok(Self {
            client,
            bucket_name: config.bucket_name,
            endpoint: config.endpoint,
            force_path_style: config.force_path_style,
        })
    }

    fn detect_content_type(&self, filename: &str, data: &[u8]) -> String {
        // Try to detect from filename extension first
        if let Some(extension) = std::path::Path::new(filename)
            .extension()
            .and_then(|ext| ext.to_str())
        {
            match extension.to_lowercase().as_str() {
                "jpg" | "jpeg" => return "image/jpeg".to_string(),
                "png" => return "image/png".to_string(),
                "gif" => return "image/gif".to_string(),
                "pdf" => return "application/pdf".to_string(),
                "txt" => return "text/plain".to_string(),
                "html" => return "text/html".to_string(),
                "css" => return "text/css".to_string(),
                "js" => return "application/javascript".to_string(),
                "json" => return "application/json".to_string(),
                "xml" => return "application/xml".to_string(),
                "zip" => return "application/zip".to_string(),
                "mp4" => return "video/mp4".to_string(),
                "mp3" => return "audio/mpeg".to_string(),
                _ => {}
            }
        }

        // Fallback to detecting from file content
        if data.len() >= 2 {
            match &data[..2] {
                [0xFF, 0xD8] => return "image/jpeg".to_string(),
                [0x89, 0x50] if data.len() >= 8 && &data[1..8] == b"NG\r\n\x1a\n" => {
                    return "image/png".to_string()
                }
                [0x47, 0x49] if data.len() >= 6 && &data[..6] == b"GIF87a" => {
                    return "image/gif".to_string()
                }
                [0x47, 0x49] if data.len() >= 6 && &data[..6] == b"GIF89a" => {
                    return "image/gif".to_string()
                }
                [0x25, 0x50] if data.len() >= 4 && &data[..4] == b"%PDF" => {
                    return "application/pdf".to_string()
                }
                _ => {}
            }
        }

        "application/octet-stream".to_string()
    }

    fn generate_key(&self, filename: Option<&str>) -> String {
        match filename {
            Some(name) => {
                let uuid = Uuid::new_v4();
                let extension = std::path::Path::new(name)
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| format!(".{}", ext))
                    .unwrap_or_default();
                format!("{}{}", uuid, extension)
            }
            None => Uuid::new_v4().to_string(),
        }
    }

    fn build_url(&self, key: &str) -> String {
        match &self.endpoint {
            Some(endpoint) => {
                if self.force_path_style {
                    format!("{}/{}/{}", endpoint.trim_end_matches('/'), self.bucket_name, key)
                } else {
                    format!("https://{}.{}/{}", self.bucket_name, endpoint.replace("https://", "").replace("http://", ""), key)
                }
            }
            None => format!("https://{}.s3.amazonaws.com/{}", self.bucket_name, key),
        }
    }
}

#[async_trait]
impl StorageService for S3StorageService {
    type Error = S3StorageError;

    async fn upload_file(&self, request: FileUploadRequest) -> Result<FileUploadResponse, Self::Error> {
        let key = self.generate_key(request.filename.as_deref());
        
        let content_type = match request.content_type {
            Some(ct) => ct,
            None => {
                let filename = request.filename.as_deref().unwrap_or("file");
                self.detect_content_type(filename, &request.data)
            }
        };

        let mut put_object = self
            .client
            .put_object()
            .bucket(&self.bucket_name)
            .key(&key)
            .body(ByteStream::from(request.data.clone()))
            .content_type(&content_type);

        if let Some(metadata) = request.metadata {
            for (key, value) in metadata {
                put_object = put_object.metadata(key, value);
            }
        }

        put_object.send().await.map_err(|e| S3StorageError::S3Error(e.to_string()))?;

        let url = self.build_url(&key);

        Ok(FileUploadResponse {
            url,
            key,
            size: request.data.len(),
            content_type,
        })
    }

    async fn delete_file(&self, key: &str) -> Result<(), Self::Error> {
        self.client
            .delete_object()
            .bucket(&self.bucket_name)
            .key(key)
            .send()
            .await
            .map_err(|e| S3StorageError::S3Error(e.to_string()))?;

        Ok(())
    }

    async fn get_file_url(&self, key: &str) -> Result<String, Self::Error> {
        Ok(self.build_url(key))
    }

    async fn file_exists(&self, key: &str) -> Result<bool, Self::Error> {
        match self
            .client
            .head_object()
            .bucket(&self.bucket_name)
            .key(key)
            .send()
            .await
        {
            Ok(_) => Ok(true),
            Err(err) => {
                let err_msg = err.to_string();
                // Check if it's a 404 Not Found error
                if err_msg.contains("NotFound") || err_msg.contains("404") {
                    Ok(false)
                } else {
                    Err(S3StorageError::S3Error(err_msg))
                }
            }
        }
    }
}