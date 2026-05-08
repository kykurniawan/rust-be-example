use bytes::Bytes;
use super::{FileUploadRequest, S3Config, S3StorageService, StorageService};

pub async fn example_usage() -> Result<(), Box<dyn std::error::Error>> {
    // Configuration for AWS S3
    let s3_config = S3Config::new(
        "my-bucket".to_string(),
        "ACCESS_KEY".to_string(),
        "SECRET_KEY".to_string(),
        "us-east-1".to_string(),
    );

    // Configuration for MinIO (S3-compatible)
    let _minio_config = S3Config::new(
        "my-bucket".to_string(),
        "ACCESS_KEY".to_string(),
        "SECRET_KEY".to_string(),
        "us-east-1".to_string(),
    )
    .with_endpoint("http://localhost:9000".to_string());

    // Create storage service
    let storage = S3StorageService::new(s3_config).await?;

    // Example file upload
    let file_data = b"Hello, World!".to_vec();
    let upload_request = FileUploadRequest::new(Bytes::from(file_data))
        .with_filename("hello.txt".to_string())
        .with_content_type("text/plain".to_string());

    let upload_response = storage.upload_file(upload_request).await?;
    println!("File uploaded: {}", upload_response.url);
    println!("File key: {}", upload_response.key);

    // Check if file exists
    let exists = storage.file_exists(&upload_response.key).await?;
    println!("File exists: {}", exists);

    // Get file URL
    let url = storage.get_file_url(&upload_response.key).await?;
    println!("File URL: {}", url);

    // Delete file
    storage.delete_file(&upload_response.key).await?;
    println!("File deleted");

    Ok(())
}

// Example with metadata
pub async fn example_with_metadata() -> Result<(), Box<dyn std::error::Error>> {
    let s3_config = S3Config::new(
        "my-bucket".to_string(),
        "ACCESS_KEY".to_string(),
        "SECRET_KEY".to_string(),
        "us-east-1".to_string(),
    );

    let storage = S3StorageService::new(s3_config).await?;

    let mut metadata = std::collections::HashMap::new();
    metadata.insert("user_id".to_string(), "12345".to_string());
    metadata.insert("upload_type".to_string(), "profile_picture".to_string());

    let file_data = b"Image data here...".to_vec();
    let upload_request = FileUploadRequest::new(Bytes::from(file_data))
        .with_filename("profile.jpg".to_string())
        .with_metadata(metadata);

    let response = storage.upload_file(upload_request).await?;
    println!("Profile picture uploaded: {}", response.url);

    Ok(())
}