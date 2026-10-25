use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use zenro_contract::reply::ErrorCode;

use crate::access::device_store::device_is_active;
use crate::access::rate_limit::Admission;
use crate::access::revoke_cut::end_stream_on_revoke;
use crate::http::error::ApiError;
use crate::server_app::App;

/* master: the token file; device: a revocable token */
enum Caller {
    Master,
    Device(String),
}

/* auth first, then the mutation rate limit */
pub async fn guard_api(State(app): State<Arc<App>>, request: Request, next: Next) -> Response {
    let presented = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::to_owned);

    let caller = match identify(&app, presented) {
        Ok(Some(caller)) => caller,
        Ok(None) => {
            tracing::warn!(path = %request.uri().path(), "rejected request without a valid token");

            return ApiError::new(
                None,
                ErrorCode::Unauthorized,
                "missing or invalid bearer token",
            )
            .into_response();
        }
        Err(error) => {
            tracing::error!(%error, "cannot read the device list");

            return ApiError::new(
                Some(app.environment_id()),
                ErrorCode::PersistenceFailed,
                "cannot check this device right now; retry",
            )
            .into_response();
        }
    };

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

    let response = next.run(request).await;

    match caller {
        Caller::Master => response,
        Caller::Device(token) => end_stream_on_revoke(response, app.data_dir.clone(), token),
    }
}

fn identify(app: &App, presented: Option<String>) -> Result<Option<Caller>, String> {
    let Some(token) = presented else {
        return Ok(None);
    };

    if app.token.matches(&token) {
        return Ok(Some(Caller::Master));
    }

    Ok(device_is_active(&app.data_dir, &token)?.then_some(Caller::Device(token)))
}
