use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use markhor_contract::warm::{WarmChatsReply, WarmChatsSettings};

use crate::http::error::ApiError;
use crate::http::write_routes::Reply;
use crate::server_app::App;
use crate::warm::policy::IDLE_TIMEOUT;

pub async fn get_warm_chats(State(app): State<Arc<App>>) -> Json<WarmChatsReply> {
    Json(warm_reply(&app))
}

pub async fn post_warm_chats(
    State(app): State<Arc<App>>,
    body: Result<Json<WarmChatsSettings>, JsonRejection>,
) -> Reply<WarmChatsReply> {
    let env = app.environment_id();
    let Json(settings) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    app.warm
        .apply(settings)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    tracing::info!(
        enabled = settings.enabled,
        cap = settings.cap.as_str(),
        "warm chats setting applied"
    );

    Ok((StatusCode::OK, Json(warm_reply(&app))))
}

fn warm_reply(app: &App) -> WarmChatsReply {
    let settings = app.warm.settings();

    WarmChatsReply {
        environment_id: app.environment_id(),
        enabled: settings.enabled,
        cap: settings.cap,
        idle_minutes: IDLE_TIMEOUT.as_secs() / 60,
        warm: app.warm.warm_ids(),
    }
}
