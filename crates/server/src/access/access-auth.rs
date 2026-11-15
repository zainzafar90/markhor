use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use markhor_contract::reply::ErrorCode;

use crate::access::device_capability::{Capabilities, Capability};
use crate::access::device_store::{device_state, now_unix};
use crate::access::log_path::logged_path;
use crate::access::proof_gate::{apply_gate, read_gate};
use crate::access::rate_limit::Admission;
use crate::access::rate_limit_keyed::{
    is_chunk_upload, is_device_admin, is_page_renew, is_presence,
};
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
    /* read live each request; host token is one */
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
            tracing::warn!(path = %logged_path(request.uri().path()), "rejected request without a valid token");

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

    if let Caller::Device {
        token, device_id, ..
    } = &caller
    {
        let checked = read_gate(&app, &request, token, device_id);

        if let Some(refused) = apply_gate(&app, device_id, checked).await {
            return refused;
        }
    }

    let owner = owner_of(&caller);

    if let Some(limited) = spend_mutation(&app, request.method(), request.uri().path(), &owner) {
        return limited;
    }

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

fn owner_of(caller: &Caller) -> DeviceOwner {
    match caller {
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
    }
}

/* presence beats spend their own per-device bucket */
fn spend_mutation(app: &App, method: &Method, path: &str, owner: &DeviceOwner) -> Option<Response> {
    let mutates = matches!(
        *method,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    );

    if !mutates || is_terminal_input(path) || is_device_admin(path) || is_chunk_upload(path) {
        return None;
    }

    let admission = if is_presence(path) {
        app.push.presence_limiter.check(owner.label())
    } else if is_page_renew(path) {
        app.page_links.renewals.check(owner.label())
    } else {
        app.limiter.check()
    };

    let Admission::Limited { retry_after_secs } = admission else {
        return None;
    };

    tracing::warn!(path = %logged_path(path), retry_after_secs, "rate limited a mutation");

    Some(
        ApiError::rate_limited(
            app.environment_id(),
            "too many requests; nothing was stored",
            retry_after_secs,
        )
        .into_response(),
    )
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

/* memory only; the flush loop writes it */
fn note_seen(app: &App, device_id: &str, stored: Option<u64>) {
    match now_unix() {
        Ok(now) => app.seen.note(device_id, stored, now),
        Err(error) => {
            tracing::warn!(%error, device = device_id, "cannot note when a device was seen")
        }
    }
}
