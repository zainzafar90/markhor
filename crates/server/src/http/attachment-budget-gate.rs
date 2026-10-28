use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{HeaderMap, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use zenro_contract::attachment::MAX_CHUNK_BYTES;

use crate::http::error::ApiError;
use crate::server_app::App;

const RETRY_AFTER_SECS: u64 = 1;

/* a chunk without a length is held at the most it can be */
fn declared_bytes(headers: &HeaderMap) -> u32 {
    let declared = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|text| text.parse::<usize>().ok())
        .unwrap_or(MAX_CHUNK_BYTES);

    declared.clamp(1, MAX_CHUNK_BYTES) as u32
}

/* holds the bytes from before the body is read until the reply is made */
pub async fn reserve_upload(State(app): State<Arc<App>>, request: Request, next: Next) -> Response {
    let bytes = declared_bytes(request.headers());
    let Ok(held) = app.uploads.budget.reserve(bytes).await else {
        tracing::warn!(bytes, path = %request.uri().path(), "upload budget full");

        return ApiError::rate_limited(
            app.environment_id(),
            "too many uploads in progress, try again",
            RETRY_AFTER_SECS,
        )
        .into_response();
    };
    let response = next.run(request).await;

    drop(held);

    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_length(value: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();

        headers.insert(header::CONTENT_LENGTH, value.parse().unwrap());

        headers
    }

    #[test]
    fn the_declared_length_is_held_and_anything_else_is_held_at_the_chunk_cap() {
        assert_eq!(declared_bytes(&with_length("1000")), 1000);
        assert_eq!(declared_bytes(&with_length("0")), 1);
        assert_eq!(
            declared_bytes(&with_length("99999999999")),
            MAX_CHUNK_BYTES as u32
        );
        assert_eq!(declared_bytes(&with_length("nope")), MAX_CHUNK_BYTES as u32);
        assert_eq!(declared_bytes(&HeaderMap::new()), MAX_CHUNK_BYTES as u32);
    }
}
