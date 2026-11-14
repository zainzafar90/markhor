use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::{Extension, Json};
use markhor_contract::ids::{ConversationId, WorktreeId};
use markhor_contract::worktree_cleanup::{CleanupReport, CleanupRequest};
use markhor_contract::worktree_edit::{
    BranchRenamedReply, ForceRemove, ForceRemoveReply, MovedFolderReply, RenameBranch,
};
use markhor_contract::worktree_setup::WorktreeSetup;

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::http::worktree_owner::require_owner;
use crate::http::worktree_reply::{move_reply, reply};
use crate::http::worktree_wire::{modern, reasons_for_client};
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;
use crate::worktree::cleanup_run::run_cleanup;
use crate::worktree::force::force_remove;
use crate::worktree::move_local::move_to_local;
use crate::worktree::move_new::move_to_worktree;
use crate::worktree::rename::rename_branch;
use crate::worktree::setup_run::{cancel_setup, read_setup, rerun_setup};

fn worktree_id(app: &App, text: &str) -> Result<WorktreeId, ApiError> {
    Ok(WorktreeId(parse_id(app.environment_id(), text)?))
}

fn chat_id(app: &App, text: &str) -> Result<ConversationId, ApiError> {
    Ok(ConversationId(parse_id(app.environment_id(), text)?))
}

/* a parked agent still holds the old folder */
async fn release_for_move(app: &App, id: ConversationId) -> Result<(), ApiError> {
    app.warm
        .refuse_busy_move(id)
        .map_err(|error| ApiError::from_op(app.environment_id(), error))?;
    app.warm.release(id, None).await;

    Ok(())
}

pub async fn post_rename_branch(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(id): Path<String>,
    body: Result<Json<RenameBranch>, JsonRejection>,
) -> Reply<BranchRenamedReply> {
    require_owner(&app, &asker)?;

    let env = app.environment_id();
    let id = worktree_id(&app, &id)?;
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    reply(
        &app,
        "rename branch",
        rename_branch(&app.worktrees, id, body).await,
    )
}

pub async fn post_force_remove(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(id): Path<String>,
    body: Result<Json<ForceRemove>, JsonRejection>,
) -> Reply<ForceRemoveReply> {
    require_owner(&app, &asker)?;

    let env = app.environment_id();
    let id = worktree_id(&app, &id)?;
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    reply(
        &app,
        "force remove",
        force_remove(&app.worktrees, id, body).await,
    )
}

pub async fn post_cleanup(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    headers: HeaderMap,
    body: Result<Json<CleanupRequest>, JsonRejection>,
) -> Reply<CleanupReport> {
    require_owner(&app, &asker)?;

    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    let result = run_cleanup(&app.worktrees, body).await.map(|mut report| {
        for kept in &mut report.kept {
            reasons_for_client(modern(&headers), &mut kept.reasons);
        }

        report
    });

    reply(&app, "cleanup", result)
}

pub async fn get_setup(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Reply<WorktreeSetup> {
    let id = chat_id(&app, &id)?;

    reply(&app, "setup read", read_setup(&app.store, id).await)
}

pub async fn post_setup_cancel(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Reply<WorktreeSetup> {
    let id = chat_id(&app, &id)?;

    reply(
        &app,
        "setup cancel",
        cancel_setup(&app.store, &app.scripts, id).await,
    )
}

pub async fn post_setup_rerun(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Reply<WorktreeSetup> {
    let id = chat_id(&app, &id)?;

    reply(
        &app,
        "setup rerun",
        rerun_setup(&app.store, &app.scripts, &app.folder_locks, id).await,
    )
}

pub async fn post_move_to_local(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(id): Path<String>,
) -> Reply<MovedFolderReply> {
    require_owner(&app, &asker)?;

    let id = chat_id(&app, &id)?;

    release_for_move(&app, id).await?;

    move_reply(
        &app,
        "move to local",
        move_to_local(&app.worktrees, id).await,
    )
}

pub async fn post_move_to_worktree(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(id): Path<String>,
) -> Reply<MovedFolderReply> {
    require_owner(&app, &asker)?;

    let id = chat_id(&app, &id)?;

    release_for_move(&app, id).await?;

    move_reply(
        &app,
        "move to worktree",
        move_to_worktree(&app.worktrees, id).await,
    )
}
