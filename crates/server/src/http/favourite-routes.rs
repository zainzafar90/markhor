use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use markhor_contract::model_favourites::{ModelFavourite, ModelFavourites, SetModelFavourite};

use crate::http::error::ApiError;
use crate::models::favourites::{list_favourites, set_favourite};
use crate::op_error::OpError;
use crate::server_app::App;

fn reply(
    app: &App,
    result: Result<Vec<ModelFavourite>, OpError>,
) -> Result<Json<ModelFavourites>, ApiError> {
    let env = app.environment_id();
    let favourites = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(ModelFavourites {
        environment_id: env,
        favourites,
    }))
}

pub async fn get_favourites(
    State(app): State<Arc<App>>,
) -> Result<Json<ModelFavourites>, ApiError> {
    let result = app.store.read(|conn| list_favourites(conn)).await;

    reply(&app, result)
}

pub async fn post_favourite(
    State(app): State<Arc<App>>,
    body: Result<Json<SetModelFavourite>, JsonRejection>,
) -> Result<Json<ModelFavourites>, ApiError> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let harness = body.harness.as_str();
    let favourite = body.favourite;
    let result = set_favourite(&app.store, body).await;

    if result.is_ok() {
        tracing::info!(harness, favourite, "model favourite set");
    }

    reply(&app, result)
}
