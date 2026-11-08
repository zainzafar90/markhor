use std::path::PathBuf;
use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use base64ct::{Base64, Encoding};
use markhor_contract::file_image::FileImage;
use markhor_contract::folder_files::FileText;
use markhor_contract::ids::ConversationId;
use serde::Deserialize;

use crate::conversation::folder::settled_folder;
use crate::files::edit_state::file_edit;
use crate::files::image::read_image;
use crate::files::open::Pin;
use crate::files::read::{read_file, relative_file};
use crate::files::root::pick_root;
use crate::http::error::ApiError;
use crate::http::file_listing_view::FolderFilesView;
use crate::http::file_name_routes::{post_file_create, post_file_rename};
use crate::http::file_write_routes::{get_file_edits, post_file, post_file_edits};
use crate::http::input::query_params;
use crate::http::write_routes::parse_id;
use crate::op_error::OpError;
use crate::project::chat::chat_references;
use crate::server_app::App;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileQuery {
    pub path: String,
    #[serde(default)]
    pub root_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListQuery {
    #[serde(default)]
    pub root_id: Option<String>,
    /* skips the 20 s server cache */
    #[serde(default)]
    pub fresh: bool,
}

pub async fn chat_root(app: &App, conversation_id: &str) -> Result<PathBuf, ApiError> {
    let conversation = ConversationId(parse_id(app.environment_id(), conversation_id)?);

    chat_root_of(app, conversation).await
}

pub async fn chat_root_of(app: &App, conversation: ConversationId) -> Result<PathBuf, ApiError> {
    let env = app.environment_id();
    let folder = app
        .store
        .read(move |conn| settled_folder(conn, conversation))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(PathBuf::from(folder.cwd))
}

/* chat folder or a listed reference */
async fn resolve_root(
    app: &App,
    conversation_id: &str,
    root_id: Option<&str>,
) -> Result<PathBuf, ApiError> {
    let env = app.environment_id();
    let conversation = ConversationId(parse_id(env, conversation_id)?);
    let cwd = chat_root_of(app, conversation).await?;

    if root_id.is_none() {
        return Ok(cwd);
    }

    let references = app
        .store
        .read(move |conn| chat_references(conn, conversation))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    pick_root(&cwd, &references, root_id).map_err(|error| ApiError::from_op(env, error))
}

pub async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, OpError> + Send + 'static,
) -> Result<T, OpError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|join| OpError::Persistence(format!("file read failed: {join}")))?
}

/* reference must still be where listed */
fn pin_for(root_id: &Option<String>) -> Pin {
    if root_id.is_some() {
        Pin::Exact
    } else {
        Pin::Trusted
    }
}

pub async fn get_files(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Result<Json<FolderFilesView>, ApiError> {
    let env = app.environment_id();
    let query = query_params(env, query)?;
    let root = resolve_root(&app, &conversation_id, query.root_id.as_deref()).await?;
    let listing = if query.root_id.is_some() {
        crate::files::list::list_reference(&root)
            .await
            .map(Arc::new)
    } else if query.fresh {
        app.files.refreshed(&root).await
    } else {
        app.files.listing(&root).await
    }
    .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(FolderFilesView {
        environment_id: env,
        root: root.to_string_lossy().into_owned(),
        root_id: query.root_id,
        listing,
    }))
}

pub async fn get_file(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    query: Result<Query<FileQuery>, QueryRejection>,
) -> Result<Json<FileText>, ApiError> {
    let env = app.environment_id();
    let query = query_params(env, query)?;
    let relative = relative_file(&query.path).map_err(|error| ApiError::from_op(env, error))?;
    let root = resolve_root(&app, &conversation_id, query.root_id.as_deref()).await?;
    let pin = pin_for(&query.root_id);
    let read = blocking(move || read_file(&root, pin, &relative))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(FileText {
        environment_id: env,
        edit: file_edit(
            query.root_id.is_some(),
            app.file_edits.enabled(),
            read.reason,
        ),
        root_id: query.root_id,
        path: query.path,
        size: read.size,
        text: read.text,
        truncated: read.truncated,
        exact: read.exact,
    }))
}

/* bytes ride inside JSON, never as a document */
pub async fn get_image(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    query: Result<Query<FileQuery>, QueryRejection>,
) -> Result<Json<FileImage>, ApiError> {
    let env = app.environment_id();
    let query = query_params(env, query)?;
    let relative = relative_file(&query.path).map_err(|error| ApiError::from_op(env, error))?;
    let root = resolve_root(&app, &conversation_id, query.root_id.as_deref()).await?;
    let pin = pin_for(&query.root_id);
    let read = blocking(move || read_image(&root, pin, &relative))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(FileImage {
        environment_id: env,
        root_id: query.root_id,
        path: query.path,
        size: read.size,
        media_type: read.media_type,
        data: Base64::encode_string(&read.bytes),
    }))
}

pub fn file_router() -> Router<Arc<App>> {
    Router::new()
        .route("/conversations/{id}/files", get(get_files))
        .route("/conversations/{id}/file", get(get_file).post(post_file))
        .route("/conversations/{id}/file/create", post(post_file_create))
        .route("/conversations/{id}/file/rename", post(post_file_rename))
        .route("/conversations/{id}/image", get(get_image))
        .route(
            "/settings/file-edits",
            get(get_file_edits).post(post_file_edits),
        )
}
