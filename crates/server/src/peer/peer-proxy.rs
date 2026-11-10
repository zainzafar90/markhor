use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, Request, State};
use axum::http::{HeaderName, HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use markhor_contract::ids::EnvironmentId;
use markhor_contract::reply::ErrorCode;

use crate::attachment::budget::Reserved;
use crate::http::attachment_budget_gate::{UploadGate, admit_upload};
use crate::http::error::ApiError;
use crate::peer::client::PeerFailure;
use crate::peer::limit::refuse_if_limited;
use crate::peer::route::{Forward, forward_rule};
use crate::peer::store::{Peer, find_peer};
use crate::server_app::App;

/* the browser's own credentials never leave the hub */
const REQUEST_HEADERS: &[&str] = &[
    "content-type",
    "content-length",
    "accept",
    "last-event-id",
    "x-markhor-worktrees",
];
const REPLY_HEADERS: &[&str] = &[
    "content-type",
    "content-length",
    "cache-control",
    "retry-after",
    "content-disposition",
    "x-content-type-options",
    "content-security-policy",
];

pub async fn proxy_peer(
    State(app): State<Arc<App>>,
    Path((peer_id, _)): Path<(String, String)>,
    request: Request,
) -> Response {
    let gate = UploadGate::new(app.uploads.budget.clone(), app.environment_id());
    let (request, _hold) = match admit_chunk(&gate, request).await {
        Ok(admitted) => admitted,
        Err(refused) => return *refused,
    };

    match forward(&app, &peer_id, request).await {
        Ok(response) => response,
        Err(error) => error.into_response(),
    }
}

/* hub chunks share the upload budget */
async fn admit_chunk(
    gate: &UploadGate,
    request: Request,
) -> Result<(Request, Option<Reserved>), Box<Response>> {
    if !is_chunk_upload(&request) {
        return Ok((request, None));
    }

    let (held, request) = admit_upload(gate, request).await?;

    Ok((request, Some(held)))
}

fn is_chunk_upload(request: &Request) -> bool {
    let rest = request
        .uri()
        .path()
        .split_once("/v1/peers/")
        .and_then(|(_, rest)| rest.split_once("/v1/"))
        .map(|(_, rest)| rest.split('/').collect::<Vec<_>>());

    request.method() == Method::PUT
        && matches!(rest.as_deref(), Some(["attachments", _, "content"]))
}

async fn forward(app: &App, peer_id: &str, request: Request) -> Result<Response, ApiError> {
    let env = app.environment_id();
    let marker = format!("/peers/{peer_id}/v1/");
    let path = request.uri().path().to_owned();

    let rule = path
        .split_once(&marker)
        .and_then(|(_, rest)| forward_rule(rest).map(|rule| (rest, rule)));

    let Some((rest, rule)) = rule else {
        return Err(ApiError::new(
            Some(env),
            ErrorCode::NotFound,
            "this route is not forwarded to peers",
        ));
    };

    let peer = find_peer(&app.data_dir, peer_id)
        .map_err(|error| {
            tracing::error!(%error, "cannot read peers");

            ApiError::persistence(env, "cannot read peers")
        })?
        .ok_or_else(|| ApiError::new(Some(env), ErrorCode::NotFound, "no such peer"))?;

    refuse_if_limited(&app.peer_client, env, &peer, rule, request.method())?;

    let target = match request.uri().query() {
        Some(query) => format!("{}/v1/{rest}?{query}", peer.url),
        None => format!("{}/v1/{rest}", peer.url),
    };

    let upstream = upstream_request(request, &target, &peer.token)
        .map_err(|message| ApiError::invalid(env, message))?;

    let deadline = rule.deadline();

    let reply = match rule {
        Forward::Stream(_) => app
            .peer_client
            .send_stream(upstream, deadline)
            .await
            .map(|reply| reply.map(Body::new)),
        Forward::Call(_) => app.peer_client.send(upstream, deadline).await,
    }
    .map_err(|failure| failure_error(env, &peer, failure))?;

    if matches!(
        reply.status(),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
    ) {
        tracing::warn!(peer = %peer.name, "peer refused the hub's token");

        return Err(ApiError::new(
            Some(env),
            ErrorCode::PeerRejected,
            format!(
                "{} refused the hub's token; mint a new one there",
                peer.name
            ),
        ));
    }

    Ok(downstream(reply))
}

fn upstream_request(
    request: Request,
    target: &str,
    token: &str,
) -> Result<axum::http::Request<Body>, String> {
    let (parts, body) = request.into_parts();

    let mut builder = axum::http::Request::builder()
        .method(parts.method)
        .uri(target);

    for name in REQUEST_HEADERS {
        for value in parts.headers.get_all(*name) {
            builder = builder.header(*name, value);
        }
    }

    let bearer = HeaderValue::from_str(&format!("Bearer {token}"))
        .map_err(|_| "the stored peer token is not a valid header".to_owned())?;

    builder
        .header(header::AUTHORIZATION, bearer)
        .body(body)
        .map_err(|error| format!("cannot build the peer request: {error}"))
}

/* streams the body as it arrives; no buffering */
fn downstream(reply: axum::http::Response<Body>) -> Response {
    let (parts, body) = reply.into_parts();
    let mut response = Response::new(Body::new(body));

    *response.status_mut() = parts.status;

    for name in REPLY_HEADERS {
        if let Some(value) = parts.headers.get(*name) {
            response
                .headers_mut()
                .insert(HeaderName::from_static(name), value.clone());
        }
    }

    response
}

fn failure_error(env: EnvironmentId, peer: &Peer, failure: PeerFailure) -> ApiError {
    match failure {
        PeerFailure::Unreachable(detail) => {
            tracing::info!(peer = %peer.name, %detail, "peer unreachable");

            ApiError::new(
                Some(env),
                ErrorCode::PeerUnreachable,
                format!("{} is offline or asleep; nothing was sent", peer.name),
            )
        }
        PeerFailure::NoReply(detail) => {
            tracing::warn!(peer = %peer.name, %detail, "peer gave no reply");

            ApiError::new(
                Some(env),
                ErrorCode::PeerNoReply,
                format!(
                    "{} did not answer in time; outcome unknown, retry with the same id",
                    peer.name
                ),
            )
        }
    }
}

#[cfg(test)]
#[path = "peer-proxy-wire-tests.rs"]
mod tests;
