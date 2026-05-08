use axum::{
    extract::Request,
    http::HeaderMap,
    middleware::Next,
    response::Response,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub user_agent: Option<String>,
    pub ip_address: Option<String>,
    pub accept_language: Option<String>,
    pub platform: Option<String>,
    pub browser: Option<String>,
    pub fingerprint: String,
}

impl DeviceInfo {
    pub fn from_headers(headers: &HeaderMap, ip: Option<String>) -> Self {
        let user_agent = headers
            .get("user-agent")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        let accept_language = headers
            .get("accept-language")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        // Extract platform and browser from user-agent
        let (platform, browser) = parse_user_agent(user_agent.as_deref());

        // Create a simple fingerprint based on available data
        let fingerprint = create_device_fingerprint(&user_agent, &ip, &accept_language);

        Self {
            user_agent,
            ip_address: ip,
            accept_language,
            platform,
            browser,
            fingerprint,
        }
    }

    pub fn to_string(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

pub async fn device_info_middleware(
    mut request: Request,
    next: Next,
) -> Response {
    let headers = request.headers().clone();
    
    // Extract IP address from headers
    let ip_address = extract_ip_address(&headers);
    
    // Create device info
    let device_info = DeviceInfo::from_headers(&headers, ip_address);
    
    // Add device info to request extensions
    request.extensions_mut().insert(device_info);
    
    next.run(request).await
}

fn extract_ip_address(headers: &HeaderMap) -> Option<String> {
    // Check various headers that might contain the real IP address
    let ip_headers = [
        "x-forwarded-for",
        "x-real-ip",
        "cf-connecting-ip", // Cloudflare
        "x-client-ip",
        "x-forwarded",
        "forwarded-for",
        "forwarded",
    ];

    for header in &ip_headers {
        if let Some(value) = headers.get(*header) {
            if let Ok(ip_str) = value.to_str() {
                // Take the first IP if there are multiple (comma-separated)
                let ip = ip_str.split(',').next().unwrap_or("").trim();
                if !ip.is_empty() && ip != "unknown" {
                    return Some(ip.to_string());
                }
            }
        }
    }

    None
}

fn parse_user_agent(user_agent: Option<&str>) -> (Option<String>, Option<String>) {
    let user_agent = match user_agent {
        Some(ua) => ua.to_lowercase(),
        None => return (None, None),
    };

    // Simple platform detection
    let platform = if user_agent.contains("windows") {
        Some("Windows".to_string())
    } else if user_agent.contains("macintosh") || user_agent.contains("mac os") {
        Some("macOS".to_string())
    } else if user_agent.contains("linux") {
        Some("Linux".to_string())
    } else if user_agent.contains("iphone") || user_agent.contains("ipad") {
        Some("iOS".to_string())
    } else if user_agent.contains("android") {
        Some("Android".to_string())
    } else {
        None
    };

    // Simple browser detection
    let browser = if user_agent.contains("chrome") && !user_agent.contains("edg") {
        Some("Chrome".to_string())
    } else if user_agent.contains("firefox") {
        Some("Firefox".to_string())
    } else if user_agent.contains("safari") && !user_agent.contains("chrome") {
        Some("Safari".to_string())
    } else if user_agent.contains("edg") {
        Some("Edge".to_string())
    } else if user_agent.contains("opera") || user_agent.contains("opr") {
        Some("Opera".to_string())
    } else {
        None
    };

    (platform, browser)
}

fn create_device_fingerprint(
    user_agent: &Option<String>,
    ip: &Option<String>,
    accept_language: &Option<String>,
) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    
    if let Some(ua) = user_agent {
        ua.hash(&mut hasher);
    }
    
    if let Some(ip) = ip {
        // Hash only the first 3 octets of IP for privacy
        let ip_parts: Vec<&str> = ip.split('.').collect();
        if ip_parts.len() >= 3 {
            format!("{}.{}.{}", ip_parts[0], ip_parts[1], ip_parts[2]).hash(&mut hasher);
        }
    }
    
    if let Some(lang) = accept_language {
        lang.hash(&mut hasher);
    }
    
    format!("{:x}", hasher.finish())
}