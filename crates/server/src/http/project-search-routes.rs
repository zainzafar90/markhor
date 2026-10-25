use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use zenro_contract::project_search::ProjectSearchResults;

use crate::http::error::ApiError;
use crate::http::file_routes::chat_root;
use crate::project_search::request::SearchParams;
use crate::project_search::run::search;
use crate::server_app::App;

/* a read; the client aborting the fetch drops this future and kills git */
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
    let searched = search(&root, &request)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(ProjectSearchResults {
        environment_id: env,
        root: root.to_string_lossy().into_owned(),
        query: request.text,
        files: searched.files,
        capped: searched.capped,
        partial: searched.partial,
    }))
}
