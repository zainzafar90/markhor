use std::sync::Arc;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use markhor_contract::project_search::{ProjectSearchResults, ProjectSearchWarm};

use crate::http::error::ApiError;
use crate::http::file_routes::chat_root;
use crate::project_search::index_run::warm;
use crate::project_search::request::SearchParams;
use crate::project_search::run::search;
use crate::server_app::App;

/* a read; the client aborting the fetch drops this future and stops the scan */
pub async fn get_project_search(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    params: Result<Query<SearchParams>, QueryRejection>,
) -> Result<Json<ProjectSearchResults>, ApiError> {
    let env = app.environment_id();
    let Query(params) = params.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let request = params
        .validate()
        .map_err(|error| ApiError::from_op(env, error))?;
    let root = chat_root(&app, &conversation_id).await?;
    let searched = search(&root, &request, &app.search_index)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(ProjectSearchResults {
        environment_id: env,
        root: root.to_string_lossy().into_owned(),
        query: request.text,
        files: searched.files,
        capped: searched.capped,
        partial: searched.partial,
        indexing: searched.indexing,
    }))
}

/* a focused chat asks for its folder's index; this never waits for it */
pub async fn post_project_search_warm(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<ProjectSearchWarm>, ApiError> {
    let root = chat_root(&app, &conversation_id).await?;

    Ok(Json(ProjectSearchWarm {
        environment_id: app.environment_id(),
        state: warm(&app.search_index, &root),
    }))
}

pub fn project_search_router() -> Router<Arc<App>> {
    Router::new()
        .route(
            "/conversations/{id}/project-search",
            get(get_project_search),
        )
        .route(
            "/conversations/{id}/project-search/warm",
            post(post_project_search_warm),
        )
}
