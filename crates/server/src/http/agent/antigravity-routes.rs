use std::sync::Arc;

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use markhor_contract::antigravity::{AntigravityCallback, AntigravityView};

use crate::http::error::ApiError;
use crate::http::input::json_body;
use crate::http::write_routes::Reply;
use crate::server_app::App;

async fn get_antigravity(State(app): State<Arc<App>>) -> Json<AntigravityView> {
    Json(app.antigravity.view().await)
}

async fn post_install(State(app): State<Arc<App>>) -> Reply<AntigravityView> {
    let view = app
        .antigravity
        .install()
        .await
        .map_err(|error| ApiError::from_op(app.environment_id(), error))?;

    Ok((StatusCode::ACCEPTED, Json(view)))
}

async fn post_sign_in(State(app): State<Arc<App>>) -> Reply<AntigravityView> {
    let view = app
        .antigravity
        .sign_in()
        .await
        .map_err(|error| ApiError::from_op(app.environment_id(), error))?;

    Ok((StatusCode::ACCEPTED, Json(view)))
}

async fn post_callback(
    State(app): State<Arc<App>>,
    body: Result<Json<AntigravityCallback>, JsonRejection>,
) -> Reply<AntigravityView> {
    let env = app.environment_id();
    let body = json_body(env, body)?;
    let view = app
        .antigravity
        .complete(&body.url)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(view)))
}

/* stops a running install or sign-in */
async fn delete_job(State(app): State<Arc<App>>) -> Json<AntigravityView> {
    Json(app.antigravity.cancel().await)
}

pub fn antigravity_router() -> Router<Arc<App>> {
    Router::new()
        .route("/antigravity", get(get_antigravity))
        .route("/antigravity/install", post(post_install))
        .route("/antigravity/sign-in", post(post_sign_in))
        .route("/antigravity/callback", post(post_callback))
        .route("/antigravity/job", delete(delete_job))
}
