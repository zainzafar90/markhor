use std::sync::Arc;
use std::time::Instant;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use markhor_contract::ids::{ConversationId, EnvironmentId};
use markhor_contract::write::OkReply;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, parse_id};
use crate::push::input::{SubscribeBody, validate_subscription};
use crate::push::store::{remove_subscription, save_subscription};
use crate::server_app::App;

#[derive(Debug, Serialize)]
pub struct PushKeyReply {
    pub environment_id: EnvironmentId,
    pub public_key: String,
}

#[derive(Debug, Serialize)]
pub struct SubscribedReply {
    pub environment_id: EnvironmentId,
    pub subscription_id: Uuid,
}

/* null: hidden or on another view */
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PresenceBody {
    pub subscription_id: Uuid,
    pub conversation_id: Option<ConversationId>,
    #[serde(default)]
    pub window_id: Option<Uuid>,
}

pub async fn get_push_key(State(app): State<Arc<App>>) -> Reply<PushKeyReply> {
    let reply = PushKeyReply {
        environment_id: app.environment_id(),
        public_key: app.push.key.public_key().to_owned(),
    };

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn post_push_subscription(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    body: Result<Json<SubscribeBody>, JsonRejection>,
) -> Reply<SubscribedReply> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let target = validate_subscription(body).map_err(|error| ApiError::from_op(env, error))?;
    let result = app
        .store
        .write(move |tx| save_subscription(tx, &target, owner.id.as_deref()))
        .await;

    match &result {
        Ok(id) => tracing::info!(subscription_id = %id, "push subscription saved"),
        Err(error) => tracing::info!(code = ?error.code(), "push subscription not saved"),
    }

    let subscription_id = result.map_err(|error| ApiError::from_op(env, error))?;
    let reply = SubscribedReply {
        environment_id: env,
        subscription_id,
    };

    Ok((StatusCode::OK, Json(reply)))
}

/* idempotent: an unknown id is already gone */
pub async fn post_push_unsubscribe(
    State(app): State<Arc<App>>,
    Path(subscription_id): Path<String>,
) -> Reply<OkReply> {
    let env = app.environment_id();
    let id = parse_id(env, &subscription_id)?;
    let removed = app
        .store
        .write(move |tx| remove_subscription(tx, id))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    app.push.presence.forget(id);
    tracing::info!(subscription_id = %id, removed, "push subscription removed");

    Ok((
        StatusCode::OK,
        Json(OkReply {
            environment_id: env,
        }),
    ))
}

pub async fn post_push_presence(
    State(app): State<Arc<App>>,
    body: Result<Json<PresenceBody>, JsonRejection>,
) -> Reply<OkReply> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    app.push.presence.report(
        body.subscription_id,
        body.window_id.unwrap_or_default(),
        body.conversation_id,
        Instant::now(),
    );

    Ok((
        StatusCode::OK,
        Json(OkReply {
            environment_id: env,
        }),
    ))
}

pub fn push_router() -> Router<Arc<App>> {
    Router::new()
        .route("/push/key", get(get_push_key))
        .route("/push/subscriptions", post(post_push_subscription))
        .route(
            "/push/subscriptions/{subscription_id}/remove",
            post(post_push_unsubscribe),
        )
        .route("/push/presence", post(post_push_presence))
}
