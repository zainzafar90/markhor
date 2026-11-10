use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use markhor_contract::git::{DiffReply, PublishBody, PublishReply};
use markhor_contract::git_action::GitMergeOptions;
use markhor_contract::ids::ConversationId;

use crate::git::chat::GitCtx;
use crate::git::diff::chat_diff;
use crate::git::merge::merge_options;
use crate::git::publish::publish_chat;
use crate::http::error::ApiError;
use crate::http::git_action_routes::{
    get_git_branches, get_git_status, post_git_branch, post_git_commit, post_git_fetch,
    post_git_merge, post_git_merge_base, post_git_pr, post_git_pull, post_git_push,
    post_git_refresh, post_git_switch,
};
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;

pub async fn get_git_merge_options(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<GitMergeOptions>, ApiError> {
    let env = app.environment_id();
    let id = ConversationId(parse_id(env, &conversation_id)?);

    merge_options(&app.store, id)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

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
    let ctx = GitCtx {
        store: &app.store,
        locks: &app.folder_locks,
        warm: &app.warm,
    };
    let result = publish_chat(ctx, conversation_id, body).await;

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

/* every /conversations/{id}/git route plus publish */
pub fn git_router() -> Router<Arc<App>> {
    Router::new()
        .route("/conversations/{id}/diff", get(get_diff))
        .route("/conversations/{id}/publish", post(post_publish))
        .route("/conversations/{id}/git/status", get(get_git_status))
        .route("/conversations/{id}/git/refresh", post(post_git_refresh))
        .route("/conversations/{id}/git/branches", get(get_git_branches))
        .route("/conversations/{id}/git/commit", post(post_git_commit))
        .route("/conversations/{id}/git/push", post(post_git_push))
        .route("/conversations/{id}/git/fetch", post(post_git_fetch))
        .route("/conversations/{id}/git/pull", post(post_git_pull))
        .route("/conversations/{id}/git/pr", post(post_git_pr))
        .route("/conversations/{id}/git/merge", post(post_git_merge))
        .route(
            "/conversations/{id}/git/merge-base",
            post(post_git_merge_base),
        )
        .route(
            "/conversations/{id}/git/merge-options",
            get(get_git_merge_options),
        )
        .route("/conversations/{id}/git/switch", post(post_git_switch))
        .route("/conversations/{id}/git/branch", post(post_git_branch))
}
