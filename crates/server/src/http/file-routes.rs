use std::path::PathBuf;
use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use serde::Deserialize;
use zenro_contract::folder_files::{FileEdit, FileText, FolderFiles, ReadOnlyReason};
use zenro_contract::ids::ConversationId;

use crate::conversation::folder::chat_folder;
use crate::files::read::{read_file, relative_file};
use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::op_error::OpError;
use crate::server_app::App;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileQuery {
    pub path: String,
}

pub async fn chat_root(app: &App, conversation_id: &str) -> Result<PathBuf, ApiError> {
    let env = app.environment_id();
    let conversation = ConversationId(parse_id(env, conversation_id)?);
    let folder = app
        .store
        .read(move |conn| chat_folder(conn, conversation))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(PathBuf::from(folder.cwd))
}

pub async fn get_files(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<FolderFiles>, ApiError> {
    let env = app.environment_id();
    let root = chat_root(&app, &conversation_id).await?;
    let listing = app
        .files
        .listing(&root)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(FolderFiles {
        environment_id: env,
        root: root.to_string_lossy().into_owned(),
        root_id: None,
        source: listing.source,
        files: listing.files.clone(),
        truncated: listing.truncated,
    }))
}

pub async fn get_file(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    query: Result<Query<FileQuery>, QueryRejection>,
) -> Result<Json<FileText>, ApiError> {
    let env = app.environment_id();
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let relative = relative_file(&query.path).map_err(|error| ApiError::from_op(env, error))?;
    let root = chat_root(&app, &conversation_id).await?;
    let read = tokio::task::spawn_blocking(move || read_file(&root, &relative))
        .await
        .map_err(|join| OpError::Persistence(format!("file read failed: {join}")))
        .and_then(|read| read)
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(FileText {
        environment_id: env,
        root_id: None,
        path: query.path,
        size: read.size,
        text: read.text,
        truncated: read.truncated,
        exact: None,
        edit: FileEdit::ReadOnly {
            reason: ReadOnlyReason::EditsDisabled,
        },
    }))
}
