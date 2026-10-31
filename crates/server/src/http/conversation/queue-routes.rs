use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use markhor_contract::ids::CommandId;
use markhor_contract::queue_edit::{EditCommand, MoveCommand, SteerQueued};
use markhor_contract::write::OkReply;

use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, parse_id};
use crate::queue::edit::edit_command;
use crate::queue::reorder::move_command;
use crate::queue::steer::steer_queued;
use crate::server_app::App;

pub async fn post_edit(
    State(app): State<Arc<App>>,
    Path(command_id): Path<String>,
    body: Result<Json<EditCommand>, JsonRejection>,
) -> Reply<OkReply> {
    let env = app.environment_id();
    let command_id = CommandId(parse_id(env, &command_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = edit_command(&app.store, command_id, body).await;

    if let Err(error) = &result {
        tracing::info!(%command_id, code = ?error.code(), "queued message not edited");
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn post_move(
    State(app): State<Arc<App>>,
    Path(command_id): Path<String>,
    body: Result<Json<MoveCommand>, JsonRejection>,
) -> Reply<OkReply> {
    let env = app.environment_id();
    let command_id = CommandId(parse_id(env, &command_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = move_command(&app.store, command_id, body).await;

    if let Err(error) = &result {
        tracing::info!(%command_id, code = ?error.code(), "queued message not moved");
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}

/* Send now for a queued row */
pub async fn post_steer(
    State(app): State<Arc<App>>,
    Path(command_id): Path<String>,
    body: Result<Json<SteerQueued>, JsonRejection>,
) -> Reply<OkReply> {
    let env = app.environment_id();
    let command_id = CommandId(parse_id(env, &command_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = steer_queued(&app.submit, command_id, body).await;

    if let Err(error) = &result {
        tracing::info!(%command_id, code = ?error.code(), "queued message not steered");
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}
