use async_trait::async_trait;
use bytes::Bytes;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct FileUploadRequest {
    pub filename: Option<String>,
    pub content_type: Option<String>,
    pub data: Bytes,
    pub metadata: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone)]
pub struct FileUploadResponse {
    pub url: String,
    pub key: String,
    pub size: usize,
    pub content_type: String,
}

#[async_trait]
pub trait StorageService: Send + Sync {
    type Error: std::error::Error + Send + Sync + 'static;

    async fn upload_file(&self, request: FileUploadRequest) -> Result<FileUploadResponse, Self::Error>;
    
    async fn delete_file(&self, key: &str) -> Result<(), Self::Error>;
    
    async fn get_file_url(&self, key: &str) -> Result<String, Self::Error>;
    
    async fn file_exists(&self, key: &str) -> Result<bool, Self::Error>;
}

impl FileUploadRequest {
    pub fn new(data: Bytes) -> Self {
        Self {
            filename: None,
            content_type: None,
            data,
            metadata: None,
        }
    }

    pub fn with_filename(mut self, filename: String) -> Self {
        self.filename = Some(filename);
        self
    }

    pub fn with_content_type(mut self, content_type: String) -> Self {
        self.content_type = Some(content_type);
        self
    }

    pub fn with_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata = Some(metadata);
        self
    }
}