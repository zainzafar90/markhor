use axum::Json;
use axum::extract::Query;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use markhor_contract::ids::EnvironmentId;

use crate::http::error::ApiError;

pub fn query_params<T>(
    env: EnvironmentId,
    params: Result<Query<T>, QueryRejection>,
) -> Result<T, ApiError> {
    params
        .map(|Query(each)| each)
        .map_err(|error| ApiError::invalid(env, error.body_text()))
}

pub fn json_body<T>(
    env: EnvironmentId,
    body: Result<Json<T>, JsonRejection>,
) -> Result<T, ApiError> {
    body.map(|Json(each)| each)
        .map_err(|error| ApiError::invalid(env, error.body_text()))
}
