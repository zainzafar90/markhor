use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use markhor_contract::shelf_setting::{ShelfReply, ShelfSetting};

use crate::conversation::shelf_setting::{read_shelf_setting, write_shelf_setting};
use crate::http::error::ApiError;
use crate::http::write_routes::Reply;
use crate::server_app::App;

pub async fn get_shelf(State(app): State<Arc<App>>) -> Reply<ShelfReply> {
    reply(&app).await
}

pub async fn post_shelf(
    State(app): State<Arc<App>>,
    body: Result<Json<ShelfSetting>, JsonRejection>,
) -> Reply<ShelfReply> {
    let env = app.environment_id();
    let Json(setting) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    app.store
        .write(move |tx| write_shelf_setting(tx, setting))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    tracing::info!(
        after = setting.after.as_str(),
        keep_open_prs = setting.keep_open_prs,
        "shelf setting applied"
    );

    reply(&app).await
}

async fn reply(app: &App) -> Reply<ShelfReply> {
    let env = app.environment_id();
    let saved = app
        .store
        .read(|conn| read_shelf_setting(conn))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    let setting = saved.unwrap_or_default();

    Ok((
        StatusCode::OK,
        Json(ShelfReply {
            environment_id: env,
            configured: saved.is_some(),
            after: setting.after,
            keep_open_prs: setting.keep_open_prs,
        }),
    ))
}
