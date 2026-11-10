use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use markhor_contract::reply::ErrorCode;

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::server_app::App;
use crate::update::state::{Refusal, UpdateStatus};

pub fn update_router() -> Router<Arc<App>> {
    Router::new()
        .route("/update", get(get_update))
        .route("/update/check", post(post_check))
        .route("/update/install", post(post_install))
}

async fn get_update(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
) -> Json<UpdateStatus> {
    Json(app.updates.status(asker.is_owner))
}

async fn post_check(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
) -> Json<UpdateStatus> {
    app.updates.check(true).await;

    Json(app.updates.status(asker.is_owner))
}

fn refused(app: &App, refusal: Refusal) -> ApiError {
    let code = match refusal {
        Refusal::RunsActive(_) | Refusal::Busy => ErrorCode::RunActive,
        Refusal::SourceBuild | Refusal::NothingNewer | Refusal::NoPackage | Refusal::Unsigned => {
            ErrorCode::Unsupported
        }
    };

    ApiError::new(Some(app.environment_id()), code, refusal.message())
}

async fn post_install(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
) -> Result<(StatusCode, Json<UpdateStatus>), ApiError> {
    if !asker.is_owner {
        tracing::warn!(by = asker.label(), "update refused: not an owner");

        return Err(ApiError::new(
            Some(app.environment_id()),
            ErrorCode::OwnerOnly,
            "only an owner device may update Markhor",
        ));
    }

    app.updates
        .start_install(
            app.submit.active_runs.clone(),
            app.scheduler.clone(),
            app.shutdown.clone(),
        )
        .map_err(|refusal| refused(&app, refusal))?;
    tracing::info!(by = asker.label(), "update started");

    Ok((StatusCode::ACCEPTED, Json(app.updates.status(true))))
}
