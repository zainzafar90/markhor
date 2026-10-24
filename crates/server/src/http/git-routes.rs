use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use zenro_contract::git::{DiffReply, PublishBody, PublishReply};
use zenro_contract::ids::ConversationId;

use crate::git::diff::chat_diff;
use crate::git::publish::publish_chat;
use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;

pub async fn get_diff(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<DiffReply>, ApiError> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);

    chat_diff(&app.store, conversation_id)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn post_publish(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<PublishBody>, JsonRejection>,
) -> Reply<PublishReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = publish_chat(&app.store, conversation_id, body).await;

    match &result {
        Ok(reply) => {
            tracing::info!(%conversation_id, branch = %reply.branch, pr = ?reply.pr_number, "chat published")
        }
        Err(error) => {
            tracing::info!(%conversation_id, code = ?error.code(), %error, "publish stopped")
        }
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}
