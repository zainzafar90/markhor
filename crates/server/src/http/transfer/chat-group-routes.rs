use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use markhor_contract::chat_group::{
    ChatGroupList, ChatGroupReply, CreateChatGroup, KeepGroupChat, KeepGroupReply,
};
use markhor_contract::ids::GroupId;

use crate::chat_group::create::create_group;
use crate::chat_group::keep::keep_group_chat;
use crate::chat_group::list::list_groups;
use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, created_or_replayed, parse_id};
use crate::server_app::App;

pub fn chat_group_router() -> Router<Arc<App>> {
    Router::new()
        .route("/chat-groups", get(get_groups).post(post_group))
        .route("/chat-groups/{group_id}/keep", post(post_keep))
}

async fn get_groups(State(app): State<Arc<App>>) -> Result<Json<ChatGroupList>, ApiError> {
    let env = app.environment_id();
    let list = list_groups(&app.store).await;

    list.map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

async fn post_group(
    State(app): State<Arc<App>>,
    body: Result<Json<CreateChatGroup>, JsonRejection>,
) -> Reply<ChatGroupReply> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let group_id = body.group_id;
    let result = create_group(&app, body).await;

    if let Err(error) = &result {
        tracing::info!(%group_id, code = ?error.code(), "chat group not created");
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;
    let started = reply
        .group
        .members
        .iter()
        .filter(|member| member.failure.is_none())
        .count();

    tracing::info!(%group_id, replayed = reply.replayed, started, "chat group create");

    Ok((created_or_replayed(reply.replayed), Json(reply)))
}

async fn post_keep(
    State(app): State<Arc<App>>,
    Path(group_id): Path<String>,
    body: Result<Json<KeepGroupChat>, JsonRejection>,
) -> Result<Json<KeepGroupReply>, ApiError> {
    let env = app.environment_id();
    let group = GroupId(parse_id(env, &group_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let kept = keep_group_chat(&app, group, body).await;

    kept.map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}
