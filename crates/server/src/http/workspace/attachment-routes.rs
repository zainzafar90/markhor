use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use markhor_contract::attachment::{AttachmentStatus, CopyAttachment, NewAttachment};
use markhor_contract::ids::{AttachmentId, ConversationId};
use markhor_contract::write::OkReply;
use serde::Deserialize;

use crate::attachment::budget::Reserved;
use crate::attachment::serve::{Content, Served, stored_file, stored_thumbnail};
use crate::attachment::stream::file_chunks;
use crate::attachment::sweep::remove_unsent;
use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::server_app::App;

type Reply = Result<Json<AttachmentStatus>, ApiError>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChunkQuery {
    pub offset: u64,
}

fn attachment(app: &App, id: &str) -> Result<AttachmentId, ApiError> {
    parse_id(app.environment_id(), id).map(AttachmentId)
}

pub async fn post_attachment(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<NewAttachment>, JsonRejection>,
) -> Reply {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let conversation = ConversationId(parse_id(env, &conversation_id)?);
    let status = app.uploads.create(conversation, body).await;

    status
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_attachment(State(app): State<Arc<App>>, Path(id): Path<String>) -> Reply {
    let env = app.environment_id();
    let status = app.uploads.status(attachment(&app, &id)?).await;

    status
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn put_attachment_content(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    query: Result<Query<ChunkQuery>, QueryRejection>,
    Extension(hold): Extension<Reserved>,
    bytes: Bytes,
) -> Reply {
    let env = app.environment_id();
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let id = attachment(&app, &id)?;
    let status = app
        .uploads
        .put_chunk(id, query.offset, bytes.to_vec(), hold)
        .await;

    status
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn post_attachment_copy(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<CopyAttachment>, JsonRejection>,
) -> Reply {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let copied = app
        .uploads
        .copy(attachment(&app, &id)?, body.conversation_id)
        .await;

    copied
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn post_attachment_remove(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Result<Json<OkReply>, ApiError> {
    let env = app.environment_id();
    let removed = remove_unsent(&app.uploads, attachment(&app, &id)?).await;

    removed
        .map(|()| {
            Json(OkReply {
                environment_id: env,
            })
        })
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_attachment_content(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    let env = app.environment_id();
    let served = stored_file(&app.uploads, attachment(&app, &id)?).await;

    served
        .map(respond)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_attachment_thumbnail(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    let env = app.environment_id();
    let served = stored_thumbnail(&app.uploads, attachment(&app, &id)?).await;

    served
        .map(respond)
        .map_err(|error| ApiError::from_op(env, error))
}

/* bytes never change; never sniffed, never scripted */
pub fn respond(served: Served) -> Response {
    let header_value =
        |text: &str| HeaderValue::from_str(text).unwrap_or(HeaderValue::from_static("attachment"));
    let (body, length) = match served.content {
        Content::Bytes(bytes) => {
            let length = bytes.len() as u64;

            (Body::from(bytes), length)
        }
        Content::File(file, length) => (Body::from_stream(file_chunks(file)), length),
    };
    let mut response = (StatusCode::OK, body).into_response();
    let headers = response.headers_mut();

    headers.insert(header::CONTENT_LENGTH, HeaderValue::from(length));
    headers.insert(header::CONTENT_TYPE, header_value(&served.content_type));
    headers.insert(
        header::CONTENT_DISPOSITION,
        header_value(&served.disposition),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; sandbox"),
    );
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=86400, immutable"),
    );

    response
}
