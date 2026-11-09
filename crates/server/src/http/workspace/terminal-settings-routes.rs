use std::sync::Arc;

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::{Extension, Json};
use markhor_contract::terminal::{SetTerminalSettings, TerminalSettings};

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::http::input::json_body;
use crate::http::write_routes::Reply;
use crate::op_error::OpError;
use crate::server_app::App;
use crate::terminal::idle_setting::{idle_limit, read_idle_hours, write_idle_hours};

pub async fn get_settings(State(app): State<Arc<App>>) -> Reply<TerminalSettings> {
    let env = app.environment_id();
    let hours = read_idle_hours(&app.data_dir).map_err(|error| ApiError::from_op(env, error))?;

    Ok((
        axum::http::StatusCode::OK,
        Json(TerminalSettings {
            environment_id: env,
            idle_hours: hours,
        }),
    ))
}

/* owners only: it limits every device's terminals */
pub async fn post_settings(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    body: Result<Json<SetTerminalSettings>, JsonRejection>,
) -> Reply<TerminalSettings> {
    let env = app.environment_id();
    let body = json_body(env, body)?;

    if !asker.is_owner {
        return Err(ApiError::from_op(
            env,
            OpError::rejected(
                markhor_contract::reply::ErrorCode::OwnerOnly,
                "only an owner device may change the terminal idle timeout",
            ),
        ));
    }

    let data_dir = app.data_dir.clone();
    let hours = body.idle_hours;
    let saved = tokio::task::spawn_blocking(move || write_idle_hours(&data_dir, hours))
        .await
        .map_err(|error| {
            tracing::error!(%error, "terminal settings task failed");

            ApiError::persistence(env, "retry")
        })?;

    saved.map_err(|error| ApiError::from_op(env, error))?;
    app.terminals.set_idle_limit(idle_limit(hours));
    tracing::info!(hours, "terminal idle timeout changed");

    Ok((
        axum::http::StatusCode::OK,
        Json(TerminalSettings {
            environment_id: env,
            idle_hours: hours,
        }),
    ))
}
