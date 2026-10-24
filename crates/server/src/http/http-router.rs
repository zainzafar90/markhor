use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::http::HeaderValue;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use tower_http::services::{ServeDir, ServeFile};
use zenro_contract::reply::ErrorCode;

use crate::access::auth::guard_api;
use crate::access::cors::cors_layer;
use crate::http::error::ApiError;
use crate::http::event_stream::get_events;
use crate::http::question_routes::post_question_answer;
use crate::http::read_routes::{
    get_blob, get_blocks, get_conversations, get_environment, get_search,
};
use crate::http::write_routes::{
    post_approval_decision, post_command, post_conversation, post_queue_resume, post_resolve,
    post_title,
};
use crate::server_app::App;

pub fn build_router(app: Arc<App>, web_dir: Option<&Path>, dev_origins: &[HeaderValue]) -> Router {
    let env = app.environment_id();
    let api = Router::new()
        .route("/environment", get(get_environment))
        .route(
            "/conversations",
            get(get_conversations).post(post_conversation),
        )
        .route("/conversations/{id}/commands", post(post_command))
        .route("/conversations/{id}/queue/resume", post(post_queue_resume))
        .route("/conversations/{id}/title", post(post_title))
        .route("/conversations/{id}/blocks", get(get_blocks))
        .route("/commands/{command_id}/resolve", post(post_resolve))
        .route(
            "/approvals/{approval_id}/decision",
            post(post_approval_decision),
        )
        .route(
            "/questions/{question_id}/answer",
            post(post_question_answer),
        )
        .route("/blobs/{blob_id}", get(get_blob))
        .route("/search", get(get_search))
        .route("/events", get(get_events))
        .fallback(
            move || async move { ApiError::new(Some(env), ErrorCode::NotFound, "no such route") },
        )
        .layer(from_fn_with_state(app.clone(), guard_api))
        .with_state(app);

    let router = Router::new().nest("/v1", api);
    let router = match web_dir {
        Some(dir) => {
            let index = ServeFile::new(dir.join("index.html"));

            router.fallback_service(ServeDir::new(dir).fallback(index))
        }
        None => router,
    };

    router.layer(cors_layer(dev_origins))
}
