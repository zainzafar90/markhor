use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use markhor_contract::ids::ProjectId;
use markhor_contract::project_icon::{ProjectIconChoices, SetProjectIcon};
use markhor_contract::write::OkReply;

use crate::http::error::ApiError;
use crate::http::file_routes::blocking;
use crate::http::write_routes::{Reply, parse_id};
use crate::project::icon::{check_icon, live_icons, store_icon};
use crate::project::row::live_project;
use crate::server_app::App;

pub fn project_icon_router() -> Router<Arc<App>> {
    Router::new()
        .route("/projects/icons", get(get_icons))
        .route("/projects/{project_id}/icon-choice", post(post_icon))
}

async fn get_icons(State(app): State<Arc<App>>) -> Result<Json<ProjectIconChoices>, ApiError> {
    let env = app.environment_id();
    let icons = app
        .store
        .read(|conn| live_icons(conn))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(ProjectIconChoices {
        environment_id: env,
        icons,
    }))
}

async fn post_icon(
    State(app): State<Arc<App>>,
    Path(project_id): Path<String>,
    body: Result<Json<SetProjectIcon>, JsonRejection>,
) -> Reply<OkReply> {
    let env = app.environment_id();
    let project = ProjectId(parse_id(env, &project_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let root = app
        .store
        .read(move |conn| live_project(conn, project).map(|found| found.path))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    let icon = body.icon;
    let checked = icon.clone();

    if let Some(choice) = checked {
        blocking(move || check_icon(std::path::Path::new(&root), &choice))
            .await
            .map_err(|error| ApiError::from_op(env, error))?;
    }

    app.store
        .write(move |tx| store_icon(tx, project, icon.as_ref()))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok((
        axum::http::StatusCode::OK,
        Json(OkReply {
            environment_id: env,
        }),
    ))
}
