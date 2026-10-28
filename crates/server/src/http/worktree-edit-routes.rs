use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use zenro_contract::ids::{ConversationId, WorktreeId};
use zenro_contract::worktree_cleanup::{CleanupReport, CleanupRequest};
use zenro_contract::worktree_edit::{
    BranchRenamedReply, ForceRemove, ForceRemoveReply, MovedFolderReply, RenameBranch,
};
use zenro_contract::worktree_setup::WorktreeSetup;

use crate::http::error::ApiError;
use crate::http::worktree_config_routes::{
    get_bases, get_env_copy, get_reusable, get_worktree_settings, post_env_copy,
    post_worktree_settings,
};
use crate::http::worktree_reply::reply;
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

pub async fn post_rename_branch(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<RenameBranch>, JsonRejection>,
) -> Reply<BranchRenamedReply> {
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
    Path(id): Path<String>,
    body: Result<Json<ForceRemove>, JsonRejection>,
) -> Reply<ForceRemoveReply> {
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
    body: Result<Json<CleanupRequest>, JsonRejection>,
) -> Reply<CleanupReport> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    reply(&app, "cleanup", run_cleanup(&app.worktrees, body).await)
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
        rerun_setup(&app.store, &app.scripts, id).await,
    )
}

pub async fn post_move_to_local(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Reply<MovedFolderReply> {
    let id = chat_id(&app, &id)?;

    /* a parked agent still holds the old folder */
    app.warm.release(id, None).await;

    reply(
        &app,
        "move to local",
        move_to_local(&app.worktrees, id).await,
    )
}

pub async fn post_move_to_worktree(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Reply<MovedFolderReply> {
    let id = chat_id(&app, &id)?;

    /* a parked agent still holds the old folder */
    app.warm.release(id, None).await;

    reply(
        &app,
        "move to worktree",
        move_to_worktree(&app.worktrees, id).await,
    )
}

pub fn worktree_router() -> Router<Arc<App>> {
    Router::new()
        .route(
            "/settings/worktrees",
            get(get_worktree_settings).post(post_worktree_settings),
        )
        .route(
            "/projects/{project_id}/worktree-env-copy",
            get(get_env_copy).post(post_env_copy),
        )
        .route("/projects/{project_id}/bases", get(get_bases))
        .route(
            "/projects/{project_id}/reusable-worktrees",
            get(get_reusable),
        )
        .route("/worktrees/cleanup", post(post_cleanup))
        .route(
            "/worktrees/{worktree_id}/rename-branch",
            post(post_rename_branch),
        )
        .route(
            "/worktrees/{worktree_id}/force-remove",
            post(post_force_remove),
        )
        .route("/conversations/{id}/worktree-setup", get(get_setup))
        .route(
            "/conversations/{id}/worktree-setup/cancel",
            post(post_setup_cancel),
        )
        .route(
            "/conversations/{id}/worktree-setup/rerun",
            post(post_setup_rerun),
        )
        .route(
            "/conversations/{id}/move-to-local",
            post(post_move_to_local),
        )
        .route(
            "/conversations/{id}/move-to-worktree",
            post(post_move_to_worktree),
        )
}
