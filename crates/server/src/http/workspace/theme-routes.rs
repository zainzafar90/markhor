use std::sync::Arc;

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::routing::get;
use axum::{Extension, Json, Router};
use markhor_contract::published_theme::{PublishedTheme, SetPublishedTheme};
use markhor_contract::reply::ErrorCode;

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::http::file_routes::blocking;
use crate::http::input::json_body;
use crate::http::write_routes::Reply;
use crate::op_error::OpError;
use crate::server_app::App;
use crate::theme::published::{read_published, write_published};

pub fn theme_router() -> Router<Arc<App>> {
    Router::new().route("/themes/published", get(get_published).post(post_published))
}

async fn get_published(State(app): State<Arc<App>>) -> Reply<PublishedTheme> {
    let env = app.environment_id();
    let data_dir = app.data_dir.clone();
    let theme = blocking(move || read_published(&data_dir))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok((
        axum::http::StatusCode::OK,
        Json(PublishedTheme {
            environment_id: env,
            theme,
        }),
    ))
}

/* owners only: it restyles every device */
async fn post_published(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    body: Result<Json<SetPublishedTheme>, JsonRejection>,
) -> Reply<PublishedTheme> {
    let env = app.environment_id();
    let body = json_body(env, body)?;

    if !asker.is_owner {
        return Err(ApiError::from_op(
            env,
            OpError::rejected(
                ErrorCode::OwnerOnly,
                "only an owner device may publish a theme",
            ),
        ));
    }

    let data_dir = app.data_dir.clone();
    let theme = body.theme.clone();

    blocking(move || write_published(&data_dir, theme))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    tracing::info!(published = body.theme.is_some(), "published theme changed");

    Ok((
        axum::http::StatusCode::OK,
        Json(PublishedTheme {
            environment_id: env,
            theme: body.theme,
        }),
    ))
}
