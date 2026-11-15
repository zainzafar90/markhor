use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use markhor_contract::idle_compaction::{IdleCompactionReply, IdleCompactionSetting};

use crate::conversation::idle_compaction::{read_idle_mode, write_idle_mode};
use crate::http::error::ApiError;
use crate::http::write_routes::Reply;
use crate::server_app::App;

pub async fn get_idle_compaction(State(app): State<Arc<App>>) -> Reply<IdleCompactionReply> {
    reply(&app).await
}

pub async fn post_idle_compaction(
    State(app): State<Arc<App>>,
    body: Result<Json<IdleCompactionSetting>, JsonRejection>,
) -> Reply<IdleCompactionReply> {
    let env = app.environment_id();
    let Json(setting) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    app.store
        .write(move |tx| write_idle_mode(tx, setting.mode))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    tracing::info!(
        mode = setting.mode.as_str(),
        "idle compaction setting applied"
    );

    reply(&app).await
}

async fn reply(app: &App) -> Reply<IdleCompactionReply> {
    let env = app.environment_id();
    let mode = app
        .store
        .read(|conn| read_idle_mode(conn))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok((
        StatusCode::OK,
        Json(IdleCompactionReply {
            environment_id: env,
            mode,
        }),
    ))
}
