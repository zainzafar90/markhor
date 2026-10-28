use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use zenro_contract::reply::ErrorCode;

use crate::access::device_capability::{Capabilities, Capability};
use crate::access::device_seen::{seen_is_stale, touch_last_seen};
use crate::access::device_store::{device_state, now_unix};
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
        is_owner: bool,
    },
}

/* id is None for the host token */
#[derive(Clone)]
pub struct DeviceOwner {
    pub id: Option<String>,
    pub capabilities: Capabilities,
    /* read live each request; the host token is one */
    pub is_owner: bool,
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

            return ApiError::persistence(
                app.environment_id(),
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

        return ApiError::rate_limited(
            app.environment_id(),
            "too many requests; nothing was stored",
            retry_after_secs,
        )
        .into_response();
    }

    let owner = match &caller {
        Caller::Master => DeviceOwner {
            id: None,
            capabilities: Capabilities::ALL,
            is_owner: true,
        },
        Caller::Device {
            device_id,
            capabilities,
            is_owner,
            ..
        } => DeviceOwner {
            id: Some(device_id.clone()),
            capabilities: *capabilities,
            is_owner: *is_owner,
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

    let Some(state) = device_state(&app.data_dir, &token)? else {
        return Ok(None);
    };

    note_seen(app, &state.device_id, state.last_seen_unix);

    Ok(Some(Caller::Device {
        token,
        device_id: state.device_id,
        capabilities: state.capabilities,
        is_owner: state.owner,
    }))
}

/* a failed note never fails the request */
fn note_seen(app: &App, device_id: &str, last_seen_unix: Option<u64>) {
    let noted = now_unix().and_then(|now| match seen_is_stale(last_seen_unix, now) {
        true => touch_last_seen(&app.data_dir, device_id, now),
        false => Ok(()),
    });

    if let Err(error) = noted {
        tracing::warn!(%error, device = device_id, "cannot note when a device was seen");
    }
}
