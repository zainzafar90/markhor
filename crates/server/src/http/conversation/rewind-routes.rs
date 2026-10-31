use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use markhor_contract::ids::ConversationId;
use markhor_contract::rewind::{
    ForkReply, ForkRequest, RewindPreview, RewindPreviewRequest, RewindReply, RewindRequest,
    RewindStateReply, RewindUndone, UndoRewindRequest,
};

use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, created_or_replayed, parse_id};
use crate::rewind::{fork, preview, undo};
use crate::server_app::App;

fn refused(code: &'static str, chat: ConversationId, error: &crate::op_error::OpError) {
    tracing::info!(conversation_id = %chat, code = ?error.code(), "{code} refused");
}

pub async fn post_rewind_preview(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<RewindPreviewRequest>, JsonRejection>,
) -> Reply<RewindPreview> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let found = preview::preview(&app.rewinds, chat, body)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(found)))
}

pub async fn post_rewind(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<RewindRequest>, JsonRejection>,
) -> Reply<RewindReply> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = crate::rewind::apply::rewind(&app.rewinds, chat, body).await;

    if let Err(error) = &result {
        refused("rewind", chat, error);
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn get_rewind(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<RewindStateReply>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);

    undo::current_state(&app.rewinds, chat)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn post_rewind_undo(
    State(app): State<Arc<App>>,
    Path((conversation_id, rewind_id)): Path<(String, String)>,
    body: Result<Json<UndoRewindRequest>, JsonRejection>,
) -> Reply<RewindUndone> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let rewind_id = parse_id(env, &rewind_id)?;
    let Json(UndoRewindRequest {}) =
        body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = undo::undo(&app.rewinds, chat, rewind_id).await;

    if let Err(error) = &result {
        refused("rewind undo", chat, error);
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn post_fork(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<ForkRequest>, JsonRejection>,
) -> Reply<ForkReply> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = fork::fork(&app.rewinds, chat, body).await;

    if let Err(error) = &result {
        refused("fork", chat, error);
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((created_or_replayed(reply.replayed), Json(reply)))
}

pub fn rewind_router() -> Router<Arc<App>> {
    Router::new()
        .route(
            "/conversations/{id}/rewind-preview",
            post(post_rewind_preview),
        )
        .route(
            "/conversations/{id}/rewind",
            get(get_rewind).post(post_rewind),
        )
        .route(
            "/conversations/{id}/rewind/{rewind_id}/undo",
            post(post_rewind_undo),
        )
        .route("/conversations/{id}/fork", post(post_fork))
}
