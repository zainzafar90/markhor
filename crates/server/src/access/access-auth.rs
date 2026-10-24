use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use zenro_contract::reply::ErrorCode;

use crate::access::rate_limit::Admission;
use crate::http::error::ApiError;
use crate::server_app::App;

/* auth first, then the mutation rate limit */
pub async fn guard_api(State(app): State<Arc<App>>, request: Request, next: Next) -> Response {
    let presented = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));

    let authorized = presented.is_some_and(|token| app.token.matches(token));

    if !authorized {
        tracing::warn!(path = %request.uri().path(), "rejected request without a valid token");

        return ApiError::new(
            None,
            ErrorCode::Unauthorized,
            "missing or invalid bearer token",
        )
        .into_response();
    }

    if request.method() == Method::POST
        && let Admission::Limited { retry_after_secs } = app.limiter.check()
    {
        tracing::warn!(path = %request.uri().path(), retry_after_secs, "rate limited a mutation");

        let mut error = ApiError::new(
            Some(app.environment_id()),
            ErrorCode::RateLimited,
            "too many requests; nothing was stored",
        );
        error.retry_after_secs = Some(retry_after_secs);

        return error.into_response();
    }

    next.run(request).await
}
