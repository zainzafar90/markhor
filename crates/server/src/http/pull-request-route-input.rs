use std::path::PathBuf;

use axum::extract::Query;
use axum::extract::rejection::QueryRejection;
use serde::Deserialize;
use zenro_contract::ids::{EnvironmentId, ProjectId};
use zenro_contract::pull_request_facts::{PrFailure, PrFailureClass};

use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::import::source::host_name;
use crate::project::row::live_project;
use crate::pull_request::failure::error_code;
use crate::server_app::App;

#[derive(Deserialize)]
pub struct ReadParams {
    #[serde(default)]
    pub cursor: Option<String>,
    #[serde(default)]
    pub refresh: Option<String>,
}

#[derive(Deserialize)]
pub struct PatchParams {
    pub path: String,
    pub head: String,
}

impl ReadParams {
    pub fn force(&self) -> bool {
        self.refresh.as_deref() == Some("1")
    }
}

pub const PATH_CAP: usize = 4096;

pub async fn project_dir(app: &App, env: EnvironmentId, id: &str) -> Result<PathBuf, ApiError> {
    let id = ProjectId(parse_id(env, id)?);
    let project = app
        .store
        .read(move |conn| live_project(conn, id))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(PathBuf::from(project.path))
}

pub fn query<T>(
    env: EnvironmentId,
    params: Result<Query<T>, QueryRejection>,
) -> Result<T, ApiError> {
    params
        .map(|Query(each)| each)
        .map_err(|error| ApiError::invalid(env, error.body_text()))
}

pub fn number_of(env: EnvironmentId, text: &str) -> Result<u64, ApiError> {
    text.parse::<u64>()
        .ok()
        .filter(|number| *number > 0)
        .ok_or_else(|| ApiError::invalid(env, "the pull request number must be a positive integer"))
}

pub fn message_of(class: PrFailureClass) -> String {
    match class {
        PrFailureClass::GhMissing => "gh is not installed on this machine".to_owned(),
        PrFailureClass::GhLoggedOut => format!(
            "gh is not signed in on {}; run gh auth login there",
            host_name()
        ),
        PrFailureClass::GhRateLimited => "GitHub is rate limiting this machine".to_owned(),
        PrFailureClass::PrNotFound => {
            "The pull request is not on GitHub any more. Refresh and look again.".to_owned()
        }
        PrFailureClass::GhUnreachable => "GitHub could not be read through gh".to_owned(),
        PrFailureClass::GhTimeout => "gh took too long; the outcome is unknown".to_owned(),
    }
}

pub fn failure_error(env: EnvironmentId, failure: PrFailure) -> ApiError {
    let message = message_of(failure.class);
    let mut error = ApiError::new(Some(env), error_code(failure.class), message);

    error.reset_at = failure.reset_at;

    error
}
