use axum::{http::StatusCode, response::Json};
use serde_json::{json, Value};

pub fn success_response(message: &str, data: Option<Value>) -> (StatusCode, Json<Value>) {
    let mut response = json!({
        "success": true,
        "message": message
    });

    if let Some(data) = data {
        response["data"] = data;
    }

    (StatusCode::OK, Json(response))
}

pub fn created_response(message: &str, data: Option<Value>) -> (StatusCode, Json<Value>) {
    let mut response = json!({
        "success": true,
        "message": message
    });

    if let Some(data) = data {
        response["data"] = data;
    }

    (StatusCode::CREATED, Json(response))
}