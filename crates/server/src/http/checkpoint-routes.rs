use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::post;
use markhor_contract::checkpoint::{
    RestoreDone, RestorePreview, RestorePreviewRequest, RestoreRequest,
};
use markhor_contract::ids::ConversationId;
use serde::Deserialize;

use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UndoBody {}

/* dry run: the files a rewind would change, nothing written */
pub async fn post_restore_preview(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<RestorePreviewRequest>, JsonRejection>,
) -> Reply<RestorePreview> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let (files, skipped) = app
        .checkpoints
        .preview(chat, body.run_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok((
        StatusCode::OK,
        Json(RestorePreview {
            environment_id: env,
            files,
            skipped,
        }),
    ))
}

pub async fn post_restore(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<RestoreRequest>, JsonRejection>,
) -> Reply<RestoreDone> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let restored = app
        .checkpoints
        .restore(
            chat,
            body.run_id,
            body.request_id,
            body.paths,
            &app.barriers,
        )
        .await
        .map_err(|error| {
            tracing::info!(conversation_id = %chat, code = ?error.code(), "restore refused");

            ApiError::from_op(env, error)
        })?;

    tracing::info!(conversation_id = %chat, restored, "files restored");

    Ok((
        StatusCode::OK,
        Json(RestoreDone {
            environment_id: env,
            restore_id: body.request_id,
            restored,
        }),
    ))
}

pub async fn post_restore_undo(
    State(app): State<Arc<App>>,
    Path((conversation_id, restore_id)): Path<(String, String)>,
    body: Result<Json<UndoBody>, JsonRejection>,
) -> Reply<RestoreDone> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let restore_id = parse_id(env, &restore_id)?;
    let Json(UndoBody {}) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let restored = app
        .checkpoints
        .undo(chat, restore_id, &app.barriers)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(conversation_id = %chat, restored, "restore undone");

    Ok((
        StatusCode::OK,
        Json(RestoreDone {
            environment_id: env,
            restore_id,
            restored,
        }),
    ))
}

pub fn checkpoint_router() -> Router<Arc<App>> {
    Router::new()
        .route(
            "/conversations/{id}/restore-preview",
            post(post_restore_preview),
        )
        .route("/conversations/{id}/restore", post(post_restore))
        .route(
            "/conversations/{id}/restore/{restore_id}/undo",
            post(post_restore_undo),
        )
}
