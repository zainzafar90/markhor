use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::write::{AbandonReply, SendAgainReply};

use crate::command::abandon::abandon_command;
use crate::command::send_again::send_again;
use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, ResumeBody, parse_id};
use crate::server_app::App;

pub async fn post_abandon(
    State(app): State<Arc<App>>,
    Path((conversation_id, command_id)): Path<(String, String)>,
    body: Result<Json<ResumeBody>, JsonRejection>,
) -> Reply<AbandonReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let command_id = CommandId(parse_id(env, &command_id)?);

    let Json(ResumeBody {}) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    let reply = abandon_command(&app.store, conversation_id, command_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(%conversation_id, %command_id, outcome = ?reply, "command abandon");

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn post_send_again(
    State(app): State<Arc<App>>,
    Path(command_id): Path<String>,
    body: Result<Json<ResumeBody>, JsonRejection>,
) -> Reply<SendAgainReply> {
    let env = app.environment_id();
    let command_id = CommandId(parse_id(env, &command_id)?);

    let Json(ResumeBody {}) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    let reply = send_again(&app.submit, command_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(%command_id, new_command_id = %reply.command_id, "command send again");

    Ok((StatusCode::OK, Json(reply)))
}
