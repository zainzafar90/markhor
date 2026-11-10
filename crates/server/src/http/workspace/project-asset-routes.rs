use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use base64ct::{Base64, Encoding};
use markhor_contract::file_image::FileImage;
use markhor_contract::ids::ProjectId;
use markhor_contract::project_file::ProjectFile;
use markhor_contract::reply::ErrorCode;

use crate::files::icon::chosen_or_found;
use crate::http::error::ApiError;
use crate::http::file_routes::blocking;
use crate::http::write_routes::parse_id;
use crate::op_error::OpError;
use crate::project::file::load_project_file;
use crate::project::icon::root_and_icon;
use crate::project::row::live_project;
use crate::server_app::App;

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
