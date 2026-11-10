use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use markhor_contract::git_action::{
    GitActionReply, GitBranchBody, GitCommitBody, GitMergeBaseBody, GitMergeBody, GitPrBody,
    GitPushBody, GitSyncBody,
};
use markhor_contract::git_status::{GitBranchList, GitStatusReply};
use markhor_contract::ids::{ConversationId, EnvironmentId};
use serde::Deserialize;

use crate::git::branch::{list_branches, new_branch, switch_branch};
use crate::git::chat::{GitCtx, load_chat};
use crate::git::commit::commit_action;
use crate::git::merge::merge_action;
use crate::git::merge_base::merge_base_action;
use crate::git::pr::pr_action;
use crate::git::push::push_action;
use crate::git::refresh::refresh_reply;
use crate::git::status::{ReplyParts, status_reply};
use crate::git::sync::{fetch_action, pull_action};
use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, parse_id};
use crate::op_error::OpError;
use crate::server_app::App;
use markhor_contract::git_status::FetchState;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BranchQuery {
    #[serde(default)]
    pub q: String,
}

fn ctx(app: &App) -> GitCtx<'_> {
    GitCtx {
        store: &app.store,
        locks: &app.folder_locks,
        warm: &app.warm,
    }
}

fn chat_id(env: EnvironmentId, text: &str) -> Result<ConversationId, ApiError> {
    Ok(ConversationId(parse_id(env, text)?))
}

fn finish<T>(
    env: EnvironmentId,
    id: ConversationId,
    name: &str,
    result: Result<T, OpError>,
) -> Reply<T> {
    match &result {
        Ok(_) => tracing::info!(conversation_id = %id, action = name, "git action done"),
        Err(error) => {
            tracing::info!(conversation_id = %id, action = name, code = ?error.code(), %error, "git action stopped")
        }
    }

    result
        .map(|reply| (StatusCode::OK, Json(reply)))
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_git_status(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<GitStatusReply>, ApiError> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let parts = ReplyParts {
        fetch: FetchState::NotRun,
        pr: None,
        pr_unavailable: None,
        resolved: None,
    };
    let reply = async {
        let chat = load_chat(&app.store, id).await?;

        status_reply(env, &chat, parts).await
    };

    reply
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn post_git_refresh(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Reply<GitStatusReply> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let result = async {
        let chat = load_chat(&app.store, id).await?;

        refresh_reply(env, &chat).await
    };

    finish(env, id, "refresh", result.await)
}

pub async fn get_git_branches(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    query: Result<Query<BranchQuery>, QueryRejection>,
) -> Result<Json<GitBranchList>, ApiError> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    list_branches(ctx(&app), id, &query.q)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn post_git_commit(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<GitCommitBody>, JsonRejection>,
) -> Reply<GitActionReply> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    finish(env, id, "commit", commit_action(ctx(&app), id, body).await)
}

pub async fn post_git_push(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<GitPushBody>, JsonRejection>,
) -> Reply<GitActionReply> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    finish(env, id, "push", push_action(ctx(&app), id, body).await)
}

pub async fn post_git_pr(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<GitPrBody>, JsonRejection>,
) -> Reply<GitActionReply> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    finish(env, id, "pr", pr_action(ctx(&app), id, body).await)
}

pub async fn post_git_merge(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<GitMergeBody>, JsonRejection>,
) -> Reply<GitActionReply> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    finish(env, id, "merge", merge_action(ctx(&app), id, body).await)
}

pub async fn post_git_merge_base(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<GitMergeBaseBody>, JsonRejection>,
) -> Reply<GitActionReply> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    finish(
        env,
        id,
        "merge_base",
        merge_base_action(ctx(&app), id, body).await,
    )
}

pub async fn post_git_switch(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<GitBranchBody>, JsonRejection>,
) -> Reply<GitActionReply> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    finish(env, id, "switch", switch_branch(ctx(&app), id, body).await)
}

pub async fn post_git_branch(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<GitBranchBody>, JsonRejection>,
) -> Reply<GitActionReply> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    finish(env, id, "branch", new_branch(ctx(&app), id, body).await)
}

pub async fn post_git_fetch(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<GitSyncBody>, JsonRejection>,
) -> Reply<GitActionReply> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    finish(env, id, "fetch", fetch_action(ctx(&app), id, body).await)
}

pub async fn post_git_pull(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<GitSyncBody>, JsonRejection>,
) -> Reply<GitActionReply> {
    let env = app.environment_id();
    let id = chat_id(env, &conversation_id)?;
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    finish(env, id, "pull", pull_action(ctx(&app), id, body).await)
}
