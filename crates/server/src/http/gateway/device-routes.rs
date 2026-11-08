use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use markhor_contract::device::{DeviceList, RenameDevice, RevokeDevice, SetDeviceSwitch};
use markhor_contract::reply::ErrorCode;

use crate::access::auth::DeviceOwner;
use crate::access::device_admin::{rename_as, revoke_as, self_revoke_unconfirmed, switch_as};
use crate::access::device_capability::Capability;
use crate::access::device_store::list_devices;
use crate::access::device_token::device_name;
use crate::access::device_view::device_list;
use crate::http::device_guard::{admit_owner, outcome_ok};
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
        .route("/devices/{device_id}/preview", post(post_preview))
        .route("/devices/{device_id}/hub", post(post_hub))
        .route("/devices/{device_id}/revoke", post(post_revoke))
}

fn list_reply(app: &App, asker: &DeviceOwner) -> Result<Json<DeviceList>, ApiError> {
    let env = app.environment_id();
    let mut devices = list_devices(&app.data_dir).map_err(|error| {
        tracing::error!(%error, "cannot list devices");

        ApiError::persistence(env, "cannot read devices; retry")
    })?;

    app.seen.overlay(&mut devices);

    Ok(Json(device_list(env, &devices, asker)))
}

fn not_saved(app: &App, what: &str, error: String) -> ApiError {
    tracing::error!(%error, what, "device change not saved");

    ApiError::persistence(app.environment_id(), "not saved; retry")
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
    admit_owner(&app, &asker, "rename")?;

    let env = app.environment_id();
    let body = json_body(env, body)?;

    device_name(&body.name).map_err(|message| ApiError::invalid(env, message))?;

    let outcome = rename_as(&app.data_dir, asker.id.as_deref(), &device_id, &body.name)
        .map_err(|error| not_saved(&app, "rename", error))?;

    outcome_ok(&app, &asker, "rename", outcome)?;
    tracing::info!(by = asker.label(), device = %device_id, "device renamed");

    list_reply(&app, &asker)
}

fn switch_reply(
    app: &App,
    asker: &DeviceOwner,
    device_id: &str,
    capability: Capability,
    body: Result<Json<SetDeviceSwitch>, JsonRejection>,
) -> Result<Json<DeviceList>, ApiError> {
    admit_owner(app, asker, "switch")?;

    let body = json_body(app.environment_id(), body)?;
    let actor = asker.id.as_deref();
    let outcome = switch_as(&app.data_dir, actor, device_id, capability, body.enabled)
        .map_err(|error| not_saved(app, "switch", error))?;

    outcome_ok(app, asker, "switch", outcome)?;
    tracing::info!(by = asker.label(), device = %device_id, ?capability, enabled = body.enabled, "device switch");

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

async fn post_preview(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(device_id): Path<String>,
    body: Result<Json<SetDeviceSwitch>, JsonRejection>,
) -> Result<Json<DeviceList>, ApiError> {
    let reply = switch_reply(&app, &asker, &device_id, Capability::Preview, body)?;

    if !reply
        .0
        .devices
        .iter()
        .any(|d| d.device_id == device_id && d.preview)
    {
        app.previews.cut_device(&device_id).await;
    }

    Ok(reply)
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
    admit_owner(&app, &asker, "revoke")?;

    let env = app.environment_id();
    let body = json_body(env, body)?;

    if self_revoke_unconfirmed(asker.id.as_deref(), &device_id, body.confirm_self) {
        return Err(ApiError::new(
            Some(env),
            ErrorCode::ConfirmRequired,
            "this is the device you are using; confirm to revoke it",
        ));
    }

    let outcome = revoke_as(&app.data_dir, asker.id.as_deref(), &device_id, false)
        .map_err(|error| not_saved(&app, "revoke", error))?;

    outcome_ok(&app, &asker, "revoke", outcome)?;
    tracing::info!(by = asker.label(), device = %device_id, "device revoked");

    list_reply(&app, &asker)
}
