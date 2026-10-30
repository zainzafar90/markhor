use std::sync::Arc;

use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::{Extension, Json};
use markhor_contract::ids::{ConversationId, ProjectId, WorktreeId};
use markhor_contract::worktree::{RemoveWorktreeReply, WorktreeList};
use markhor_contract::write::{ArchiveConversation, ArchiveReply};
use serde::Deserialize;

use crate::access::auth::DeviceOwner;
use crate::conversation::archive::{commit_archive, finish_archive, unarchive_conversation};
use crate::http::error::ApiError;
use crate::http::worktree_owner::require_owner;
use crate::http::worktree_wire::{list_for_client, modern, removal_for_client};
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;
use crate::worktree::guards::Rules;
use crate::worktree::list::list_worktrees;
use crate::worktree::remove::remove_worktree;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorktreeQuery {
    #[serde(default)]
    pub project_id: Option<String>,
}

pub async fn get_worktrees(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    query: Result<Query<WorktreeQuery>, QueryRejection>,
) -> Result<Json<WorktreeList>, ApiError> {
    let env = app.environment_id();
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let project_id = match query.project_id.as_deref() {
        None | Some("") => None,
        Some(text) => Some(ProjectId(parse_id(env, text)?)),
    };

    let mut list = list_worktrees(&app.worktrees, project_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    if !modern(&headers) {
        list.worktrees =
            crate::worktree::legacy_status::complete_statuses(&app.worktrees, list.worktrees).await;
    }

    list_for_client(modern(&headers), &mut list);

    Ok(Json(list))
}

pub async fn post_worktree_remove(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    headers: HeaderMap,
    Path(worktree_id): Path<String>,
) -> Reply<RemoveWorktreeReply> {
    require_owner(&app, &asker)?;

    let env = app.environment_id();
    let worktree_id = WorktreeId(parse_id(env, &worktree_id)?);
    let result = remove_worktree(&app.worktrees, worktree_id, Rules::Manual).await;

    match &result {
        Ok(removal) => tracing::info!(%worktree_id, outcome = ?removal.outcome, "worktree remove"),
        Err(error) => tracing::info!(%worktree_id, code = ?error.code(), "worktree remove failed"),
    }

    let mut removal = result.map_err(|error| ApiError::from_op(env, error))?;

    removal_for_client(modern(&headers), &mut removal);

    Ok((
        StatusCode::OK,
        Json(RemoveWorktreeReply {
            environment_id: env,
            removal,
        }),
    ))
}

pub async fn post_archive(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    headers: HeaderMap,
    Path(conversation_id): Path<String>,
    body: Result<Json<ArchiveConversation>, JsonRejection>,
) -> Reply<ArchiveReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    if body.remove_worktree {
        require_owner(&app, &asker)?;
    }

    let archived = commit_archive(&app.store, conversation_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    /* before the fallible worktree cleanup */
    app.warm.release(conversation_id, None).await;
    app.mcp.revoke_chat(conversation_id);
    app.terminals
        .end_chat(conversation_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    let mut reply = finish_archive(&app.worktrees, archived, body)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    if let Some(removal) = &mut reply.worktree {
        removal_for_client(modern(&headers), removal);
    }

    tracing::info!(%conversation_id, replayed = reply.replayed, "conversation archived");

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn post_unarchive(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Reply<ArchiveReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let reply = unarchive_conversation(&app.store, &app.folder_locks, conversation_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(%conversation_id, replayed = reply.replayed, "conversation unarchived");

    Ok((StatusCode::OK, Json(reply)))
}
