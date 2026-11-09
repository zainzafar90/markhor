use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use markhor_contract::ids::{ConversationId, EnvironmentId};
use markhor_contract::preview::{
    GatewayState, OpenPreview, PreviewServers, PreviewSlotReply, PreviewSlots,
};
use markhor_contract::reply::ErrorCode;

use crate::access::auth::DeviceOwner;
use crate::access::device_capability::Capability;
use crate::access::local_only::local_only_gate;
use crate::conversation::folder::chat_folder;
use crate::http::capability_gate::{Gate, require_capability};
use crate::http::error::ApiError;
use crate::http::input::json_body;
use crate::http::preview_ticket_routes::{get_location, post_close, post_ticket};
use crate::http::write_routes::{Reply, created_or_replayed, parse_id};
use crate::preview::registry_types::OpenError;
use crate::preview::scan::Located;
use crate::preview::target::FIRST_PORT;
use crate::server_app::App;

pub fn preview_router(app: Arc<App>) -> Router<Arc<App>> {
    let gate = Gate {
        app,
        capability: Capability::Preview,
    };
    let gated = Router::new()
        .route("/conversations/{id}/preview/servers", get(get_servers))
        .route(
            "/conversations/{id}/preview/slots",
            get(get_slots).post(post_slot),
        )
        .route(
            "/conversations/{id}/preview/slots/{slot}/ticket",
            post(post_ticket),
        )
        .route(
            "/conversations/{id}/preview/slots/{slot}/location",
            get(get_location),
        )
        .route_layer(from_fn_with_state(gate, require_capability));

    /* close stays ungated so switched-off devices leave */
    Router::new()
        .route(
            "/conversations/{id}/preview/slots/{slot}/close",
            post(post_close),
        )
        .merge(gated)
}

pub(super) fn off(env: EnvironmentId) -> ApiError {
    ApiError::new(
        Some(env),
        ErrorCode::PreviewOff,
        "preview is off while the server allows a public bind",
    )
}

fn scan_failed(env: EnvironmentId, error: &str) -> ApiError {
    tracing::warn!(%error, "preview scan failed");

    ApiError::persistence(env, "cannot look for dev servers right now; retry")
}

async fn get_servers(
    State(app): State<Arc<App>>,
    Path(chat): Path<String>,
) -> Result<Json<PreviewServers>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &chat)?);
    let gateway = app.previews.gateway();

    let servers = match gateway {
        GatewayState::PublicBind => Vec::new(),
        GatewayState::Ready => app
            .previews
            .servers_for(chat)
            .await
            .map_err(|error| scan_failed(env, &error))?,
    };

    Ok(Json(PreviewServers {
        environment_id: env,
        gateway,
        servers,
    }))
}

async fn get_slots(
    State(app): State<Arc<App>>,
    Path(chat): Path<String>,
) -> Result<Json<PreviewSlots>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &chat)?);

    Ok(Json(PreviewSlots {
        environment_id: env,
        slots: app.previews.list(chat).await,
    }))
}

fn open_error(env: EnvironmentId, error: OpenError) -> ApiError {
    match error {
        OpenError::Off => off(env),
        OpenError::Limit => ApiError::new(
            Some(env),
            ErrorCode::PreviewLimit,
            "10 previews are open; close one first",
        ),
        OpenError::Refused(refusal) => ApiError::invalid(env, refusal.message()),
        OpenError::Gone => {
            ApiError::new(Some(env), ErrorCode::NotFound, "that server just stopped")
        }
        OpenError::Failed(reason) => {
            tracing::error!(%reason, "cannot open a preview slot");

            ApiError::persistence(env, "the preview could not start; retry")
        }
    }
}

async fn post_slot(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    Path(chat): Path<String>,
    body: Result<Json<OpenPreview>, JsonRejection>,
) -> Reply<PreviewSlotReply> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &chat)?);
    let body = json_body(env, body)?;

    local_only_gate(&app).map_err(|_| off(env))?;

    if body.port < FIRST_PORT {
        return Err(ApiError::invalid(
            env,
            "previews reach ports 1024 and above only",
        ));
    }

    app.store
        .read(move |conn| chat_folder(conn, chat))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    let located = app
        .previews
        .locate(chat, body.port, body.confirmed)
        .await
        .map_err(|error| scan_failed(env, &error))?;

    let found = match located {
        Located::Found(found) => found,
        Located::NotListening => {
            return Err(ApiError::new(
                Some(env),
                ErrorCode::NotFound,
                "nothing answers on that port",
            ));
        }
        Located::NeedsConfirm => {
            return Err(ApiError::new(
                Some(env),
                ErrorCode::ConfirmRequired,
                "Markhor did not start that server; confirm to open it",
            ));
        }
    };

    let opened = app
        .previews
        .open(chat, found)
        .await
        .map_err(|error| open_error(env, error))?;

    tracing::info!(
        device = owner.label(),
        %chat,
        slot = opened.slot.slot,
        port = opened.slot.upstream_port,
        replayed = opened.replayed,
        "preview open"
    );

    Ok((
        created_or_replayed(opened.replayed),
        Json(PreviewSlotReply {
            environment_id: env,
            replayed: opened.replayed,
            slot: opened.slot,
        }),
    ))
}
