use std::io::{Seek, SeekFrom};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use markhor_contract::ids::EnvironmentId;
use markhor_contract::reply::ErrorCode;

use crate::attachment::stream::chunks_upto;
use crate::files::media::{FULL_CAP_BYTES, Window, media_type, window};
use crate::files::open::{Opened, open_regular};
use crate::files::read::relative_file;
use crate::http::error::ApiError;
use crate::http::file_routes::{FileQuery, blocking, pin_for, resolve_root};
use crate::http::input::query_params;
use crate::op_error::OpError;
use crate::server_app::App;

fn respond(status: StatusCode, media: &'static str, length: u64, body: Body) -> Response {
    let mut response = (status, body).into_response();
    let headers = response.headers_mut();

    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(media));
    headers.insert(header::CONTENT_LENGTH, HeaderValue::from(length));
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; sandbox"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));

    response
}

fn unsatisfiable(size: u64) -> Response {
    let mut response = StatusCode::RANGE_NOT_SATISFIABLE.into_response();

    if let Ok(value) = HeaderValue::from_str(&format!("bytes */{size}")) {
        response.headers_mut().insert(header::CONTENT_RANGE, value);
    }

    response
}

/* re-checked each call; type from the real path */
pub async fn open_media(
    app: &App,
    conversation_id: &str,
    path: &str,
    root_id: Option<&str>,
) -> Result<(&'static str, Opened), ApiError> {
    let env = app.environment_id();
    let relative = relative_file(path).map_err(|error| ApiError::from_op(env, error))?;
    let root = resolve_root(app, conversation_id, root_id).await?;
    let pin = pin_for(&root_id.map(str::to_owned));
    let opened = blocking(move || open_regular(&root, pin, &relative))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    let media = media_type(&opened.resolved.to_string_lossy())
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok((media, opened))
}

pub fn stream_window(
    env: EnvironmentId,
    media: &'static str,
    mut opened: Opened,
    headers: &HeaderMap,
) -> Result<Response, ApiError> {
    let size = opened.metadata.len();
    let asked = headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok());

    match window(asked, size) {
        Window::Unsatisfiable => Ok(unsatisfiable(size)),
        Window::Whole if size > FULL_CAP_BYTES => Err(ApiError::from_op(
            env,
            OpError::rejected(
                ErrorCode::FileTooLarge,
                "the file is over the 32 MiB limit; ask for a range",
            ),
        )),
        Window::Whole => Ok(respond(
            StatusCode::OK,
            media,
            size,
            Body::from_stream(chunks_upto(opened.file, size)),
        )),
        Window::Part { start, end } => {
            opened.file.seek(SeekFrom::Start(start)).map_err(|error| {
                ApiError::from_op(env, OpError::Persistence(format!("cannot seek: {error}")))
            })?;

            let length = end - start + 1;
            let mut response = respond(
                StatusCode::PARTIAL_CONTENT,
                media,
                length,
                Body::from_stream(chunks_upto(opened.file, length)),
            );

            if let Ok(value) = HeaderValue::from_str(&format!("bytes {start}-{end}/{size}")) {
                response.headers_mut().insert(header::CONTENT_RANGE, value);
            }

            Ok(response)
        }
    }
}

pub async fn get_media(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    headers: HeaderMap,
    query: Result<Query<FileQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let env = app.environment_id();
    let query = query_params(env, query)?;
    let (media, opened) = open_media(
        &app,
        &conversation_id,
        &query.path,
        query.root_id.as_deref(),
    )
    .await?;

    stream_window(env, media, opened, &headers)
}
