use std::io::{Seek, SeekFrom};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use markhor_contract::reply::ErrorCode;

use crate::attachment::stream::chunks_upto;
use crate::files::media::{FULL_CAP_BYTES, Window, media_type, window};
use crate::files::open::open_regular;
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

pub async fn get_media(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    headers: HeaderMap,
    query: Result<Query<FileQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let env = app.environment_id();
    let query = query_params(env, query)?;
    let media = media_type(&query.path).map_err(|error| ApiError::from_op(env, error))?;
    let relative = relative_file(&query.path).map_err(|error| ApiError::from_op(env, error))?;
    let root = resolve_root(&app, &conversation_id, query.root_id.as_deref()).await?;
    let pin = pin_for(&query.root_id);
    let mut opened = blocking(move || open_regular(&root, pin, &relative))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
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
