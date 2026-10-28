use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::Deserialize;
use zenro_contract::ids::{ConversationId, ProjectId, WorktreeId};
use zenro_contract::worktree::{RemoveWorktreeReply, WorktreeList};
use zenro_contract::write::{ArchiveConversation, ArchiveReply};

use crate::conversation::archive::{commit_archive, finish_archive, unarchive_conversation};
use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;
use crate::worktree::list::list_worktrees;
use crate::worktree::remove::{Rules, remove_worktree};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorktreeQuery {
    #[serde(default)]
    pub project_id: Option<String>,
}

pub async fn get_worktrees(
    State(app): State<Arc<App>>,
    query: Result<Query<WorktreeQuery>, QueryRejection>,
) -> Result<Json<WorktreeList>, ApiError> {
    let env = app.environment_id();
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let project_id = match query.project_id.as_deref() {
        None | Some("") => None,
        Some(text) => Some(ProjectId(parse_id(env, text)?)),
    };

    list_worktrees(&app.store, &app.barriers, &app.folder_locks, project_id)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn post_worktree_remove(
    State(app): State<Arc<App>>,
    Path(worktree_id): Path<String>,
) -> Reply<RemoveWorktreeReply> {
    let env = app.environment_id();
    let worktree_id = WorktreeId(parse_id(env, &worktree_id)?);
    let result = remove_worktree(
        &app.store,
        &app.barriers,
        &app.folder_locks,
        worktree_id,
        Rules::Manual,
    )
    .await;

    match &result {
        Ok(removal) => tracing::info!(%worktree_id, outcome = ?removal.outcome, "worktree remove"),
        Err(error) => tracing::info!(%worktree_id, code = ?error.code(), "worktree remove failed"),
    }

    let removal = result.map_err(|error| ApiError::from_op(env, error))?;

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
    Path(conversation_id): Path<String>,
    body: Result<Json<ArchiveConversation>, JsonRejection>,
) -> Reply<ArchiveReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let archived = commit_archive(&app.store, conversation_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    /* before the fallible worktree cleanup */
    app.warm.release(conversation_id, None).await;
    app.terminals.end_chat(conversation_id);
    app.mcp.revoke_chat(conversation_id);

    let reply = finish_archive(&app.store, &app.barriers, &app.folder_locks, archived, body)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(%conversation_id, replayed = reply.replayed, "conversation archived");

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn post_unarchive(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Reply<ArchiveReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let reply = unarchive_conversation(&app.store, conversation_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(%conversation_id, replayed = reply.replayed, "conversation unarchived");

    Ok((StatusCode::OK, Json(reply)))
}
