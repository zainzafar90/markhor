use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, Bytes, HttpBody, to_bytes};
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::access::auth::DeviceOwner;
use crate::access::device_capability::Capability;
use crate::access::device_store::list_devices;
use crate::access::log_path::logged_path;
use crate::http::error::ApiError;
use crate::http::transfer_step_limits::step_body_limit;
use crate::server_app::App;
use crate::transfer::hub_guard::as_hub_device;
use markhor_contract::reply::ErrorCode;

/* paired hub only; read live, never from sign-in */
pub fn check_hub(app: &App, owner: &DeviceOwner) -> Result<(), ApiError> {
    let env = app.environment_id();
    let Some(id) = owner.id.as_deref() else {
        return Err(ApiError::new(
            Some(env),
            ErrorCode::HubOnly,
            "the host token cannot drive a move; use the hub's device token \
             (markhor device add <name> --hub)",
        ));
    };
    let devices = list_devices(&app.data_dir).map_err(|error| {
        tracing::error!(%error, "cannot read the device list for a hub check");

        ApiError::persistence(env, "cannot check this device right now; retry")
    })?;
    let is_hub = devices
        .iter()
        .any(|device| device.device_id == id && device.capabilities.has(Capability::Hub));

    match is_hub {
        true => Ok(()),
        false => Err(ApiError::new(
            Some(env),
            ErrorCode::HubOnly,
            format!("only the hub may do this; on this machine run: markhor device hub {id} on"),
        )),
    }
}

const BODY_DEADLINE: Duration = Duration::from_secs(120);

/* reads body, re-asks; each write re-asks under lock */
pub async fn recheck_hub_after_body(
    State(app): State<Arc<App>>,
    request: Request,
    next: Next,
) -> Response {
    let Some(owner) = request.extensions().get::<DeviceOwner>().cloned() else {
        tracing::error!("hub recheck ran before sign-in");

        return StatusCode::UNAUTHORIZED.into_response();
    };
    let (parts, body) = request.into_parts();
    let body = match step_body_limit(&parts.method, parts.uri.path()) {
        None => body,
        Some(limit) => match collect_body(body, limit).await {
            Ok(bytes) => Body::from(bytes),
            Err(refusal) => {
                tracing::warn!(path = %logged_path(parts.uri.path()), status = %refusal, "move step body not read");

                return refusal.into_response();
            }
        },
    };

    if let Err(error) = check_hub(&app, &owner) {
        tracing::warn!(device = owner.label(), path = %logged_path(parts.uri.path()), "hub-only route refused after its body");

        return error.into_response();
    }

    let Some(device_id) = owner.id.clone() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };

    as_hub_device(device_id, next.run(Request::from_parts(parts, body))).await
}

async fn collect_body(body: Body, limit: usize) -> Result<Bytes, StatusCode> {
    let declared = body.size_hint().upper();

    if declared.is_some_and(|size| size > limit as u64) {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }

    match tokio::time::timeout(BODY_DEADLINE, to_bytes(body, limit)).await {
        Ok(Ok(bytes)) => Ok(bytes),
        Ok(Err(_)) => Err(StatusCode::PAYLOAD_TOO_LARGE),
        Err(_) => Err(StatusCode::REQUEST_TIMEOUT),
    }
}
