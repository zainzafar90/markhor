use std::time::Duration;

use axum::http::{HeaderName, HeaderValue, Method, header};
use tower_http::cors::{AllowOrigin, CorsLayer};

/* exact dev origins only; anything else gets nothing */
pub fn cors_layer(dev_origins: &[HeaderValue]) -> CorsLayer {
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(dev_origins.iter().cloned()))
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("last-event-id"),
        ])
        .expose_headers([header::RETRY_AFTER])
        .max_age(Duration::from_secs(600))
}

pub fn parse_dev_origin(origin: &str) -> Result<HeaderValue, String> {
    let rest = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
        .ok_or_else(|| format!("dev origin {origin} must start with http:// or https://"))?;

    let valid_host = !rest.is_empty()
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'));

    if !valid_host {
        return Err(format!(
            "dev origin {origin} must be scheme://host[:port] with no path"
        ));
    }

    HeaderValue::from_str(origin).map_err(|error| format!("dev origin {origin}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins_must_be_exact_scheme_host_port() {
        assert!(parse_dev_origin("http://localhost:5173").is_ok());
        assert!(parse_dev_origin("http://localhost:5173/").is_err());
        assert!(parse_dev_origin("localhost:5173").is_err());
        assert!(parse_dev_origin("http://*").is_err());
    }
}
