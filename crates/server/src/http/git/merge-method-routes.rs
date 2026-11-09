use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Extension, Json, Router};
use markhor_contract::ids::ProjectId;
use markhor_contract::project_merge_method::{ProjectMergeMethod, SetProjectMergeMethod};

use crate::access::auth::DeviceOwner;
use crate::git::merge_setting::{change_setting, read_setting};
use crate::http::error::ApiError;
use crate::http::worktree_owner::require_owner;
use crate::http::worktree_reply::reply;
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;

pub async fn get_merge_method(
    State(app): State<Arc<App>>,
    Path(project): Path<String>,
) -> Reply<ProjectMergeMethod> {
    let project = ProjectId(parse_id(app.environment_id(), &project)?);

    reply(
        &app,
        "merge method read",
        read_setting(&app.store, project).await,
    )
}

pub async fn post_merge_method(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    Path(project): Path<String>,
    body: Result<Json<SetProjectMergeMethod>, JsonRejection>,
) -> Reply<ProjectMergeMethod> {
    require_owner(&app, &asker)?;

    let env = app.environment_id();
    let project = ProjectId(parse_id(env, &project)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    reply(
        &app,
        "merge method change",
        change_setting(&app.store, project, body).await,
    )
}

pub fn merge_method_router() -> Router<Arc<App>> {
    Router::new().route(
        "/projects/{project_id}/merge-method",
        get(get_merge_method).post(post_merge_method),
    )
}
