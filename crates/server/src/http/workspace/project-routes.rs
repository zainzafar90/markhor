use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use base64ct::{Base64, Encoding};
use markhor_contract::browse::BrowsePage;
use markhor_contract::file_image::FileImage;
use markhor_contract::ids::ProjectId;
use markhor_contract::project::{
    CloneProject, CreateProject, OpenProject, ProjectList, ProjectReply, UpdateProject,
};
use markhor_contract::project_file::ProjectFile;
use markhor_contract::reply::ErrorCode;
use markhor_contract::write::OkReply;
use serde::Deserialize;

use crate::files::icon::chosen_or_found;
use crate::http::error::ApiError;
use crate::http::file_routes::blocking;
use crate::http::query_number::empty_as_none;
use crate::http::write_routes::{Reply, created_or_replayed, parse_id};
use crate::op_error::OpError;
use crate::project::browse::{BrowseQuery, browse_folder};
use crate::project::create::{ProjectContext, clone_project, create_project, open_project};
use crate::project::file::load_project_file;
use crate::project::icon::root_and_icon;
use crate::project::list::{ProjectQuery, list_projects};
use crate::project::remove::remove_project;
use crate::project::row::live_project;
use crate::project::update::update_project;
use crate::server_app::App;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PagedQuery {
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub cursor: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub limit: Option<u32>,
}

fn context(app: &App) -> ProjectContext<'_> {
    ProjectContext {
        store: &app.store,
        roots: &app.roots,
        adapters: &app.submit.adapters,
    }
}

fn reply(app: &App, what: &str, result: Result<ProjectReply, OpError>) -> Reply<ProjectReply> {
    let env = app.environment_id();

    match &result {
        Ok(reply) => {
            tracing::info!(project_id = %reply.project.project_id, replayed = reply.replayed, "project {what}")
        }
        Err(error) => tracing::info!(code = ?error.code(), "project {what} refused"),
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((created_or_replayed(reply.replayed), Json(reply)))
}

pub async fn get_projects(
    State(app): State<Arc<App>>,
    query: Result<Query<PagedQuery>, QueryRejection>,
) -> Result<Json<ProjectList>, ApiError> {
    let env = app.environment_id();
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    if query.path.is_some() {
        return Err(ApiError::invalid(env, "path is not a project list filter"));
    }

    let query = ProjectQuery {
        q: query.q,
        cursor: query.cursor.filter(|cursor| !cursor.is_empty()),
        limit: query.limit,
    };

    list_projects(&app.store, query)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn post_project(
    State(app): State<Arc<App>>,
    body: Result<Json<CreateProject>, JsonRejection>,
) -> Reply<ProjectReply> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    reply(&app, "create", create_project(&context(&app), body).await)
}

pub async fn post_project_open(
    State(app): State<Arc<App>>,
    body: Result<Json<OpenProject>, JsonRejection>,
) -> Reply<ProjectReply> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    reply(&app, "open", open_project(&context(&app), body).await)
}

pub async fn post_project_clone(
    State(app): State<Arc<App>>,
    body: Result<Json<CloneProject>, JsonRejection>,
) -> Reply<ProjectReply> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    reply(&app, "clone", clone_project(&context(&app), body).await)
}

pub async fn post_project_update(
    State(app): State<Arc<App>>,
    Path(project_id): Path<String>,
    body: Result<Json<UpdateProject>, JsonRejection>,
) -> Reply<ProjectReply> {
    let env = app.environment_id();
    let project_id = ProjectId(parse_id(env, &project_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = update_project(&context(&app), project_id, body).await;
    let (_, Json(reply)) = reply(&app, "update", result)?;

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn post_project_remove(
    State(app): State<Arc<App>>,
    Path(project_id): Path<String>,
) -> Reply<OkReply> {
    let env = app.environment_id();
    let project_id = ProjectId(parse_id(env, &project_id)?);
    let reply = remove_project(&app.store, project_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(%project_id, "project removed");

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn get_browse(
    State(app): State<Arc<App>>,
    query: Result<Query<PagedQuery>, QueryRejection>,
) -> Result<Json<BrowsePage>, ApiError> {
    let env = app.environment_id();
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let query = BrowseQuery {
        path: query.path,
        q: query.q,
        cursor: query.cursor.filter(|cursor| !cursor.is_empty()),
        limit: query.limit,
    };

    browse_folder(app.roots.clone(), env, query)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_project_icon(
    State(app): State<Arc<App>>,
    Path(project_id): Path<String>,
) -> Result<Json<FileImage>, ApiError> {
    let env = app.environment_id();
    let project_id = ProjectId(parse_id(env, &project_id)?);
    let (root, chosen) = app
        .store
        .read(move |conn| root_and_icon(conn, project_id))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    let found = blocking(move || chosen_or_found(std::path::Path::new(&root), chosen))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    let (path, image) = found.ok_or_else(|| {
        ApiError::from_op(
            env,
            OpError::rejected(ErrorCode::PathNotFound, "no project icon"),
        )
    })?;

    Ok(Json(FileImage {
        environment_id: env,
        root_id: None,
        path,
        size: image.size,
        media_type: image.media_type,
        data: Base64::encode_string(&image.bytes),
    }))
}

pub async fn get_project_file(
    State(app): State<Arc<App>>,
    Path(project_id): Path<String>,
) -> Result<Json<ProjectFile>, ApiError> {
    let env = app.environment_id();
    let project_id = ProjectId(parse_id(env, &project_id)?);
    let root = app
        .store
        .read(move |conn| live_project(conn, project_id).map(|project| project.path))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    blocking(move || load_project_file(env, project_id, std::path::Path::new(&root)))
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}
