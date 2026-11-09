use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use base64ct::{Base64, Encoding};
use markhor_contract::file_image::FileImage;

use crate::files::image::read_image;
use crate::files::read::relative_file;
use crate::http::error::ApiError;
use crate::http::file_routes::{FileQuery, blocking, pin_for, resolve_root};
use crate::http::input::query_params;
use crate::server_app::App;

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
