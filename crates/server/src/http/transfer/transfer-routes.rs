use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use markhor_contract::ids::{EnvironmentId, TransferId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::transfer::{PreviewTransfer, StartTransfer, TransferPreview, TransferView};

use crate::access::device_capability::Capability;
use crate::http::capability_gate::{Gate, require_capability};
use crate::http::error::ApiError;
use crate::http::hub_gate::recheck_hub_after_body;
use crate::http::input::json_body;
use crate::http::transfer_source_routes::source_router;
use crate::http::transfer_target_routes::target_router;
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;
use crate::transfer::hub::{cancel_transfer, get_transfer, resolve_transfer, start_transfer};
use crate::transfer::preview::preview;
use crate::transfer::step_error::StepError;

/* a machine's answer, worded for the person who asked */
pub fn api_of(env: EnvironmentId, error: StepError) -> ApiError {
    match error {
        StepError::Refused { code, message } => ApiError::new(Some(env), code, message),
        StepError::Unreachable(message) => ApiError::new(
            Some(env),
            ErrorCode::PeerUnreachable,
            format!("{message}; nothing was moved"),
        ),
        StepError::NoReply(message) => ApiError::new(
            Some(env),
            ErrorCode::PeerNoReply,
            format!("{message}; outcome unknown, nothing was changed here"),
        ),
        StepError::Broken(detail) => {
            tracing::error!(%detail, "a move step broke");

            ApiError::persistence(env, "not confirmed; retry with the same id")
        }
    }
}

fn transfer_id(env: EnvironmentId, text: &str) -> Result<TransferId, ApiError> {
    parse_id(env, text).map(TransferId)
}

async fn post_preview(
    State(app): State<Arc<App>>,
    body: Result<Json<PreviewTransfer>, JsonRejection>,
) -> Result<Json<TransferPreview>, ApiError> {
    let env = app.environment_id();
    let request = json_body(env, body)?;

    preview(&app, request)
        .await
        .map(Json)
        .map_err(|error| api_of(env, error))
}

async fn post_transfer(
    State(app): State<Arc<App>>,
    body: Result<Json<StartTransfer>, JsonRejection>,
) -> Reply<TransferView> {
    let env = app.environment_id();
    let request = json_body(env, body)?;
    let started = start_transfer(&app, request)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    let status = match started.replayed {
        true => StatusCode::OK,
        false => StatusCode::ACCEPTED,
    };

    Ok((status, Json(started)))
}

async fn get_one(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Result<Json<TransferView>, ApiError> {
    let env = app.environment_id();

    get_transfer(&app, transfer_id(env, &id)?)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

async fn post_resolve(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Result<Json<TransferView>, ApiError> {
    let env = app.environment_id();

    resolve_transfer(&app, transfer_id(env, &id)?)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

async fn post_cancel(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Result<Json<TransferView>, ApiError> {
    let env = app.environment_id();

    cancel_transfer(&app, transfer_id(env, &id)?)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub fn transfer_router(app: Arc<App>) -> Router<Arc<App>> {
    let gate = Gate {
        app: app.clone(),
        capability: Capability::Hub,
    };
    let steps = Router::new()
        .merge(source_router())
        .merge(target_router())
        .route_layer(from_fn_with_state(app, recheck_hub_after_body))
        .route_layer(from_fn_with_state(gate, require_capability));

    Router::new()
        .route("/transfers/preview", post(post_preview))
        .route("/transfers", post(post_transfer))
        .route("/transfers/{id}", get(get_one))
        .route("/transfers/{id}/resolve", post(post_resolve))
        .route("/transfers/{id}/cancel", post(post_cancel))
        .merge(steps)
}
