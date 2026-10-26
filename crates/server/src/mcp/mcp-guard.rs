use axum::http::HeaderMap;
use axum::http::header::{AUTHORIZATION, HOST, ORIGIN};

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /* a browser page or a rebound DNS name, not an agent */
    NotLoopback,
    NoToken,
}

fn is_loopback_host(authority: &str) -> bool {
    let host = match authority.strip_prefix('[') {
        Some(rest) => rest.split(']').next().unwrap_or_default(),
        None => authority.split(':').next().unwrap_or_default(),
    };

    matches!(host, "127.0.0.1" | "localhost" | "::1")
}

fn origin_is_loopback(origin: &str) -> bool {
    origin
        .strip_prefix("http://")
        .is_some_and(is_loopback_host)
}

/* DNS rebinding and cross-site fetches never reach a token check */
pub fn check_headers(headers: &HeaderMap) -> Result<&str, Refusal> {
    let host = headers
        .get(HOST)
        .and_then(|value| value.to_str().ok())
        .ok_or(Refusal::NotLoopback)?;

    if !is_loopback_host(host) {
        return Err(Refusal::NotLoopback);
    }

    if let Some(origin) = headers.get(ORIGIN) {
        let loopback = origin.to_str().is_ok_and(origin_is_loopback);

        if !loopback {
            return Err(Refusal::NotLoopback);
        }
    }

    bearer(headers).ok_or(Refusal::NoToken)
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(AUTHORIZATION)?.to_str().ok()?;
    let token = value.strip_prefix("Bearer ")?.trim();

    (!token.is_empty()).then_some(token)
}

#[cfg(test)]
#[path = "mcp-guard-tests.rs"]
mod tests;
