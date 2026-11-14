use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use markhor_contract::background_task::{BackgroundTasksReply, ShowBackgroundTasks};

use crate::background::settings::apply_switches;
use crate::http::error::ApiError;
use crate::http::write_routes::Reply;
use crate::server_app::App;

pub async fn get_background_tasks(State(app): State<Arc<App>>) -> Json<BackgroundTasksReply> {
    Json(switches_reply(&app))
}

pub async fn post_background_tasks(
    State(app): State<Arc<App>>,
    body: Result<Json<ShowBackgroundTasks>, JsonRejection>,
) -> Reply<BackgroundTasksReply> {
    let env = app.environment_id();
    let Json(shown) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    apply_switches(&app.store, shown)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    tracing::info!(
        claude = shown.claude,
        codex = shown.codex,
        opencode = shown.opencode,
        "background tasks setting applied"
    );

    Ok((StatusCode::OK, Json(switches_reply(&app))))
}

fn switches_reply(app: &App) -> BackgroundTasksReply {
    let shown = app.store.background_tasks().shown();

    BackgroundTasksReply {
        environment_id: app.environment_id(),
        claude: shown.claude,
        codex: shown.codex,
        opencode: shown.opencode,
    }
}
