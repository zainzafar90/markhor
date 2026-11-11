use std::sync::Arc;
use std::time::Instant;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::Response;
use markhor_contract::ids::EnvironmentId;
use markhor_contract::media_link::MediaLink;
use markhor_contract::reply::ErrorCode;

use crate::access::rate_limit::Admission;
use crate::files::media_links::{MediaTarget, is_link_id};
use crate::http::error::ApiError;
use crate::http::file_media_routes::{open_media, stream_window};
use crate::http::file_routes::FileQuery;
use crate::http::input::query_params;
use crate::server_app::App;

fn playable(env: EnvironmentId, media: &str) -> Result<(), ApiError> {
    if media.starts_with("audio/") || media.starts_with("video/") {
        return Ok(());
    }

    Err(ApiError::new(
        Some(env),
        ErrorCode::Unsupported,
        "only audio and video get a media link",
    ))
}

pub async fn post_media_link(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    query: Result<Query<FileQuery>, QueryRejection>,
) -> Result<Json<MediaLink>, ApiError> {
    let env = app.environment_id();
    let query = query_params(env, query)?;
    let root_id = query.root_id.as_deref();
    let (media, opened) = open_media(&app, &conversation_id, &query.path, root_id).await?;

    playable(env, media)?;

    let target = MediaTarget {
        conversation_id,
        path: query.path,
        root_id: query.root_id,
    };
    let id = app
        .media_links
        .mint(target, Instant::now())
        .map_err(|reason| {
            tracing::error!(%reason, "cannot mint a media link");

            ApiError::persistence(env, "cannot make a media link right now; retry")
        })?;

    Ok(Json(MediaLink {
        environment_id: env,
        path: format!("/v1/media-links/{id}"),
        size: opened.metadata.len(),
    }))
}

/* no bearer: the unguessable id is the credential */
pub async fn get_media_link(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let env = app.environment_id();

    if let Admission::Limited { retry_after_secs } = app.media_links.limiter.check() {
        return Err(ApiError::rate_limited(
            env,
            "too many media reads",
            retry_after_secs,
        ));
    }

    let target = is_link_id(&id)
        .then(|| app.media_links.find(&id, Instant::now()))
        .flatten()
        .ok_or_else(|| ApiError::new(Some(env), ErrorCode::NotFound, "no such media link"))?;
    let root_id = target.root_id.as_deref();
    let (media, opened) = open_media(&app, &target.conversation_id, &target.path, root_id).await?;

    playable(env, media)?;

    let mut response = stream_window(env, media, opened, &headers)?;
    let sent = response.headers_mut();

    sent.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    sent.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );

    Ok(response)
}
