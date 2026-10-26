use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use zenro_contract::reply::ErrorCode;

use crate::access::device_capability::{Capabilities, Capability};
use crate::access::device_store::device_state;
use crate::access::rate_limit::Admission;
use crate::access::revoke_cut::end_stream_on_revoke;
use crate::http::error::ApiError;
use crate::server_app::App;
use crate::terminal::paths::is_terminal_input;

/* master: the token file; device: a revocable token */
enum Caller {
    Master,
    Device {
        token: String,
        device_id: String,
        capabilities: Capabilities,
    },
}

/* id is None for the host token */
#[derive(Clone)]
pub struct DeviceOwner {
    pub id: Option<String>,
    pub capabilities: Capabilities,
}

impl DeviceOwner {
    pub fn label(&self) -> &str {
        self.id.as_deref().unwrap_or("host")
    }
}

/* auth first, then the mutation rate limit */
pub async fn guard_api(State(app): State<Arc<App>>, mut request: Request, next: Next) -> Response {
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

    let path = request.uri().path().to_owned();

    if request.method() == Method::POST
        && !is_terminal_input(&path)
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

    let owner = match &caller {
        Caller::Master => DeviceOwner {
            id: None,
            capabilities: Capabilities::ALL,
        },
        Caller::Device {
            device_id,
            capabilities,
            ..
        } => DeviceOwner {
            id: Some(device_id.clone()),
            capabilities: *capabilities,
        },
    };

    request.extensions_mut().insert(owner);

    let response = next.run(request).await;

    match caller {
        Caller::Master => response,
        Caller::Device { token, .. } => {
            let required = response.extensions().get::<Capability>().copied();

            end_stream_on_revoke(response, app.data_dir.clone(), token, required)
        }
    }
}

fn identify(app: &App, presented: Option<String>) -> Result<Option<Caller>, String> {
    let Some(token) = presented else {
        return Ok(None);
    };

    if app.token.matches(&token) {
        return Ok(Some(Caller::Master));
    }

    Ok(
        device_state(&app.data_dir, &token)?.map(|state| Caller::Device {
            token,
            device_id: state.device_id,
            capabilities: state.capabilities,
        }),
    )
}
