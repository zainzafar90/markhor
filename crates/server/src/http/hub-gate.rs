use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use zenro_contract::transfer_steps::TRANSFER_JSON_BYTES;

use crate::access::auth::DeviceOwner;
use crate::access::device_capability::Capability;
use crate::access::device_store::list_devices;
use crate::http::error::ApiError;
use crate::server_app::App;
use zenro_contract::reply::ErrorCode;

/* only a paired device marked as the hub; read live, never from the sign-in */
pub fn check_hub(app: &App, owner: &DeviceOwner) -> Result<(), ApiError> {
    let env = app.environment_id();
    let Some(id) = owner.id.as_deref() else {
        return Err(ApiError::new(
            Some(env),
            ErrorCode::HubOnly,
            "the host token cannot drive a move; use the hub's device token \
             (zenro device add <name> --hub)",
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
            format!("only the hub may do this; on this machine run: zenro device hub {id} on"),
        )),
    }
}

/* the longest a move step may take to send its body */
const BODY_DEADLINE: Duration = Duration::from_secs(120);

/* runs inside the hub gate: reads the body, then asks again before any work */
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
    let bytes = match tokio::time::timeout(BODY_DEADLINE, to_bytes(body, TRANSFER_JSON_BYTES)).await
    {
        Ok(Ok(bytes)) => bytes,
        Ok(Err(error)) => {
            tracing::warn!(%error, path = %parts.uri.path(), "move step body not read");

            return StatusCode::PAYLOAD_TOO_LARGE.into_response();
        }
        Err(_) => {
            tracing::warn!(path = %parts.uri.path(), "move step body timed out");

            return StatusCode::REQUEST_TIMEOUT.into_response();
        }
    };

    if let Err(error) = check_hub(&app, &owner) {
        tracing::warn!(device = owner.label(), path = %parts.uri.path(), "hub-only route refused after its body");

        return error.into_response();
    }

    next.run(Request::from_parts(parts, Body::from(bytes)))
        .await
}
