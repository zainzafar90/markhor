use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use zenro_contract::ids::{ConversationId, TerminalId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::terminal::{
    OpenTerminal, SetDeviceTerminal, TerminalAccess, TerminalDevice, TerminalList,
    TerminalPermission, TerminalReply,
};

use crate::access::auth::DeviceOwner;
use crate::access::device_capability::Capability;
use crate::access::device_store::{list_devices, set_device_capability};
use crate::access::local_only::local_only_gate;
use crate::http::capability_gate::{Gate, require_capability};
use crate::http::device_routes::require_owner;
use crate::http::error::ApiError;
use crate::http::input::json_body;
use crate::http::terminal_io_routes::{get_output, post_input, post_resize};
use crate::http::write_routes::{Reply, created_or_replayed, parse_id};
use crate::server_app::App;
use crate::terminal::access::permission;
use crate::terminal::open::open_terminal;

pub fn terminal_router(app: Arc<App>) -> Router<Arc<App>> {
    let gate = Gate {
        app,
        capability: Capability::Terminal,
    };
    let gated = Router::new()
        .route("/terminal/devices/{device_id}", post(post_device))
        .route(
            "/conversations/{id}/terminals",
            get(get_terminals).post(post_terminal),
        )
        .route("/terminals/{id}/output", get(get_output))
        .route("/terminals/{id}/input", post(post_input))
        .route("/terminals/{id}/resize", post(post_resize))
        .route("/terminals/{id}/close", post(post_close))
        .route_layer(from_fn_with_state(gate, require_capability));

    Router::new()
        .route("/terminal/access", get(get_access))
        .merge(gated)
}

fn access_reply(app: &App, owner: &DeviceOwner) -> Result<TerminalAccess, ApiError> {
    let env = app.environment_id();
    let allowed = permission(local_only_gate(app).is_ok(), owner);
    let devices = match allowed {
        TerminalPermission::Allowed => list_devices(&app.data_dir).map_err(|error| {
            tracing::error!(%error, "cannot list devices");

            ApiError::persistence(env, "retry")
        })?,
        _ => Vec::new(),
    };

    Ok(TerminalAccess {
        environment_id: env,
        permission: allowed,
        devices: devices
            .into_iter()
            .map(|device| TerminalDevice {
                enabled: device.capabilities.has(Capability::Terminal),
                device_id: device.device_id,
                name: device.name,
            })
            .collect(),
    })
}

async fn get_access(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
) -> Result<Json<TerminalAccess>, ApiError> {
    access_reply(&app, &owner).map(Json)
}

async fn post_device(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    Path(device_id): Path<String>,
    body: Result<Json<SetDeviceTerminal>, JsonRejection>,
) -> Result<Json<TerminalAccess>, ApiError> {
    require_owner(&app, &owner, "terminal switch")?;

    let env = app.environment_id();
    let body = json_body(env, body)?;

    let found = set_device_capability(
        &app.data_dir,
        &device_id,
        Capability::Terminal,
        body.enabled,
    )
    .map_err(|error| {
        tracing::error!(%error, "cannot save the terminal switch");

        ApiError::persistence(env, "not saved; retry")
    })?;

    if !found {
        return Err(ApiError::new(
            Some(env),
            ErrorCode::NotFound,
            "no such device",
        ));
    }

    tracing::info!(by = %owner.label(), device = %device_id, enabled = body.enabled, "terminal switch");

    access_reply(&app, &owner).map(Json)
}

async fn get_terminals(
    State(app): State<Arc<App>>,
    Path(conversation): Path<String>,
) -> Result<Json<TerminalList>, ApiError> {
    let env = app.environment_id();
    let conversation = ConversationId(parse_id(env, &conversation)?);

    Ok(Json(TerminalList {
        environment_id: env,
        terminals: app.terminals.list(conversation).await,
    }))
}

async fn post_terminal(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    Path(conversation): Path<String>,
    body: Result<Json<OpenTerminal>, JsonRejection>,
) -> Reply<TerminalReply> {
    let env = app.environment_id();
    let conversation = ConversationId(parse_id(env, &conversation)?);
    let body = json_body(env, body)?;

    let opened = open_terminal(&app.terminals, &app.store, conversation, owner.label(), body)
        .await
        .inspect_err(|error| {
            tracing::warn!(device = owner.label(), %conversation, code = ?error.code(), "terminal open refused");
        })
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(
        device = owner.label(),
        %conversation,
        terminal_id = %opened.info.terminal_id,
        replayed = opened.replayed,
        "terminal open"
    );

    Ok((
        created_or_replayed(opened.replayed),
        Json(TerminalReply {
            environment_id: env,
            replayed: opened.replayed,
            terminal: opened.info,
        }),
    ))
}

async fn post_close(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<TerminalReply>), ApiError> {
    let env = app.environment_id();
    let id = TerminalId(parse_id(env, &id)?);

    let info = app
        .terminals
        .close(id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(device = owner.label(), terminal_id = %id, "terminal close");

    Ok((
        StatusCode::OK,
        Json(TerminalReply {
            environment_id: env,
            replayed: false,
            terminal: info,
        }),
    ))
}
