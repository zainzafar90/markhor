use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::{Extension, Json};
use markhor_contract::ids::ProjectId;
use markhor_contract::worktree_base::BaseList;
use markhor_contract::worktree_reuse::ReusableList;
use markhor_contract::worktree_settings::{
    ProjectEnvCopy, ProjectNewChats, SetProjectEnvCopy, SetProjectNewChats, SetWorktreeSettings,
    WorktreeSettings,
};

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::http::worktree_owner::require_owner;
use crate::http::worktree_reply::reply;
use crate::http::write_routes::{Reply, parse_id};
use crate::op_error::OpError;
use crate::project::row::find_project;
use crate::server_app::App;
use crate::worktree::base_list::list_bases;
use crate::worktree::config_set::{change_env_copy, change_settings, read_env_copy, read_settings};
use crate::worktree::new_chats::{change_new_chats, read_new_chats};
use crate::worktree::reuse::list_reusable;

async fn project_dir(app: &App, project: ProjectId) -> Result<std::path::PathBuf, OpError> {
    let found = app
        .store
        .read(move |conn| find_project(conn, project))
        .await?
        .filter(|stored| !stored.removed)
        .ok_or_else(|| OpError::not_found("project not found"))?;

    Ok(found.project.path.into())
}

pub async fn get_worktree_settings(State(app): State<Arc<App>>) -> Reply<WorktreeSettings> {
    reply(&app, "settings read", read_settings(&app.store).await)
}

/* root changes move file creation; owners only */
pub async fn post_worktree_settings(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    body: Result<Json<SetWorktreeSettings>, JsonRejection>,
) -> Reply<WorktreeSettings> {
    require_owner(&app, &asker)?;

    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = change_settings(&app.store, &app.roots.home, body).await;

    reply(&app, "settings change", result)
}

pub async fn get_env_copy(
    State(app): State<Arc<App>>,
    Path(project): Path<String>,
) -> Reply<ProjectEnvCopy> {
    let project = ProjectId(parse_id(app.environment_id(), &project)?);

    reply(
        &app,
        "env copy read",
        read_env_copy(&app.store, project).await,
    )
}

pub async fn post_env_copy(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(project): Path<String>,
    body: Result<Json<SetProjectEnvCopy>, JsonRejection>,
) -> Reply<ProjectEnvCopy> {
    require_owner(&app, &asker)?;

    let env = app.environment_id();
    let project = ProjectId(parse_id(env, &project)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    reply(
        &app,
        "env copy change",
        change_env_copy(&app.store, project, body).await,
    )
}

pub async fn get_new_chats(
    State(app): State<Arc<App>>,
    Path(project): Path<String>,
) -> Reply<ProjectNewChats> {
    let project = ProjectId(parse_id(app.environment_id(), &project)?);

    reply(
        &app,
        "new chats read",
        read_new_chats(&app.store, project).await,
    )
}

pub async fn post_new_chats(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(project): Path<String>,
    body: Result<Json<SetProjectNewChats>, JsonRejection>,
) -> Reply<ProjectNewChats> {
    require_owner(&app, &asker)?;

    let env = app.environment_id();
    let project = ProjectId(parse_id(env, &project)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    reply(
        &app,
        "new chats change",
        change_new_chats(&app.store, project, body).await,
    )
}

pub async fn get_bases(
    State(app): State<Arc<App>>,
    Path(project): Path<String>,
) -> Reply<BaseList> {
    let project = ProjectId(parse_id(app.environment_id(), &project)?);
    let result = match project_dir(&app, project).await {
        Ok(dir) => list_bases(&dir, app.environment_id()).await,
        Err(error) => Err(error),
    };

    reply(&app, "bases", result)
}

pub async fn get_reusable(
    State(app): State<Arc<App>>,
    Path(project): Path<String>,
) -> Reply<ReusableList> {
    let project = ProjectId(parse_id(app.environment_id(), &project)?);

    reply(
        &app,
        "reusable",
        list_reusable(&app.worktrees, project).await,
    )
}
