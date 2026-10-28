use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use zenro_contract::device::{DeviceList, RenameDevice, RevokeDevice, SetDeviceSwitch};
use zenro_contract::reply::ErrorCode;

use crate::access::auth::DeviceOwner;
use crate::access::device_admin::{Outcome, revoke_guarded, self_revoke_unconfirmed};
use crate::access::device_capability::Capability;
use crate::access::device_rename::rename_device;
use crate::access::device_store::{list_devices, set_device_capability};
use crate::access::device_token::device_name;
use crate::access::device_view::device_list;
use crate::http::device_link_routes::post_pairing_link;
use crate::http::error::ApiError;
use crate::http::input::json_body;
use crate::server_app::App;

pub fn device_router() -> Router<Arc<App>> {
    Router::new()
        .route("/devices", get(get_devices))
        .route("/devices/pairing-links", post(post_pairing_link))
        .route("/devices/{device_id}/rename", post(post_rename))
        .route("/devices/{device_id}/terminal", post(post_terminal))
        .route("/devices/{device_id}/hub", post(post_hub))
        .route("/devices/{device_id}/revoke", post(post_revoke))
}

/* every route that changes a device or mints a link */
pub fn require_owner(app: &App, asker: &DeviceOwner, what: &str) -> Result<(), ApiError> {
    if asker.is_owner {
        return Ok(());
    }

    tracing::warn!(
        by = asker.label(),
        what,
        "device change refused: not an owner"
    );

    Err(ApiError::new(
        Some(app.environment_id()),
        ErrorCode::OwnerOnly,
        "only an owner device may change devices",
    ))
}

fn list_reply(app: &App, asker: &DeviceOwner) -> Result<Json<DeviceList>, ApiError> {
    let env = app.environment_id();
    let devices = list_devices(&app.data_dir).map_err(|error| {
        tracing::error!(%error, "cannot list devices");

        ApiError::persistence(env, "cannot read devices; retry")
    })?;

    Ok(Json(device_list(env, &devices, asker)))
}

fn not_saved(app: &App, what: &str, error: String) -> ApiError {
    tracing::error!(%error, what, "device change not saved");

    ApiError::persistence(app.environment_id(), "not saved; retry")
}

fn no_such_device(app: &App) -> ApiError {
    ApiError::new(
        Some(app.environment_id()),
        ErrorCode::NotFound,
        "no such device",
    )
}

async fn get_devices(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
) -> Result<Json<DeviceList>, ApiError> {
    list_reply(&app, &asker)
}

async fn post_rename(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(device_id): Path<String>,
    body: Result<Json<RenameDevice>, JsonRejection>,
) -> Result<Json<DeviceList>, ApiError> {
    require_owner(&app, &asker, "rename")?;

    let env = app.environment_id();
    let body = json_body(env, body)?;

    device_name(&body.name).map_err(|message| ApiError::invalid(env, message))?;

    match rename_device(&app.data_dir, &device_id, &body.name) {
        Ok(true) => tracing::info!(by = asker.label(), device = %device_id, "device renamed"),
        Ok(false) => return Err(no_such_device(&app)),
        Err(error) => return Err(not_saved(&app, "rename", error)),
    }

    list_reply(&app, &asker)
}

fn switch_reply(
    app: &App,
    asker: &DeviceOwner,
    device_id: &str,
    capability: Capability,
    body: Result<Json<SetDeviceSwitch>, JsonRejection>,
) -> Result<Json<DeviceList>, ApiError> {
    require_owner(app, asker, "switch")?;

    let body = json_body(app.environment_id(), body)?;

    match set_device_capability(&app.data_dir, device_id, capability, body.enabled) {
        Ok(true) => {
            tracing::info!(by = asker.label(), device = %device_id, ?capability, enabled = body.enabled, "device switch")
        }
        Ok(false) => return Err(no_such_device(app)),
        Err(error) => return Err(not_saved(app, "switch", error)),
    }

    list_reply(app, asker)
}

async fn post_terminal(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(device_id): Path<String>,
    body: Result<Json<SetDeviceSwitch>, JsonRejection>,
) -> Result<Json<DeviceList>, ApiError> {
    switch_reply(&app, &asker, &device_id, Capability::Terminal, body)
}

async fn post_hub(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(device_id): Path<String>,
    body: Result<Json<SetDeviceSwitch>, JsonRejection>,
) -> Result<Json<DeviceList>, ApiError> {
    switch_reply(&app, &asker, &device_id, Capability::Hub, body)
}

async fn post_revoke(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(device_id): Path<String>,
    body: Result<Json<RevokeDevice>, JsonRejection>,
) -> Result<Json<DeviceList>, ApiError> {
    require_owner(&app, &asker, "revoke")?;

    let env = app.environment_id();
    let body = json_body(env, body)?;

    if self_revoke_unconfirmed(asker.id.as_deref(), &device_id, body.confirm_self) {
        return Err(ApiError::new(
            Some(env),
            ErrorCode::ConfirmRequired,
            "this is the device you are using; confirm to revoke it",
        ));
    }

    match revoke_guarded(&app.data_dir, &device_id) {
        Ok(Outcome::Done) => {
            tracing::info!(by = asker.label(), device = %device_id, "device revoked")
        }
        Ok(Outcome::NotFound) => return Err(no_such_device(&app)),
        Ok(Outcome::LastOwner) => {
            tracing::warn!(by = asker.label(), device = %device_id, "revoke refused: last owner");

            return Err(ApiError::new(
                Some(env),
                ErrorCode::LastOwner,
                "this is the last owner device; make another device an owner first",
            ));
        }
        Err(error) => return Err(not_saved(&app, "revoke", error)),
    }

    list_reply(&app, &asker)
}
