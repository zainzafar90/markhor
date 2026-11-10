use std::path::PathBuf;

use markhor_contract::ids::{EnvironmentId, ProjectId};
use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};
use markhor_contract::pull_request_list::{PrListFilter, PrListState};
use serde::Deserialize;

use crate::git::gh::signed_out_message;
use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::project::row::live_project;
use crate::pull_request::failure::error_code;
use crate::pull_request::list_filter::check_filter;
use crate::pull_request::repo::{Remote, Scope, resolve_remote};
use crate::server_app::App;

#[derive(Deserialize)]
pub struct ReadParams {
    #[serde(default)]
    pub cursor: Option<String>,
    #[serde(default)]
    pub refresh: Option<String>,
    #[serde(default)]
    pub state: Option<PrListState>,
    #[serde(default)]
    pub mine: Option<String>,
    #[serde(default)]
    pub review_requested: Option<String>,
    #[serde(default)]
    pub draft: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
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

    /* flags are "1"; an empty label means none */
    pub fn filter(&self, env: EnvironmentId) -> Result<PrListFilter, ApiError> {
        let flag = |value: &Option<String>| value.as_deref() == Some("1");
        let some = |value: &Option<String>| value.clone().filter(|text| !text.is_empty());
        let filter = PrListFilter {
            state: self.state.unwrap_or_default(),
            mine: flag(&self.mine),
            review_requested: flag(&self.review_requested),
            draft: flag(&self.draft),
            label: some(&self.label),
        };

        check_filter(&filter).map_err(|error| ApiError::from_op(env, error))?;

        Ok(filter)
    }
}

pub struct ProjectScope {
    pub id: ProjectId,
    pub dir: PathBuf,
    pub repo: String,
}

impl ProjectScope {
    pub fn scope(&self) -> Scope<'_> {
        Scope {
            dir: &self.dir,
            repo: &self.repo,
        }
    }
}

pub async fn project_remote(
    app: &App,
    env: EnvironmentId,
    id: &str,
) -> Result<(ProjectId, PathBuf, Remote), ApiError> {
    let id = ProjectId(parse_id(env, id)?);
    let project = app
        .store
        .read(move |conn| live_project(conn, id))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    let dir = PathBuf::from(project.path);
    let remote = resolve_remote(&dir)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok((id, dir, remote))
}

pub async fn project_scope(
    app: &App,
    env: EnvironmentId,
    id: &str,
) -> Result<ProjectScope, ApiError> {
    let (id, dir, remote) = project_remote(app, env, id).await?;

    github_scope(env, id, dir, remote)
}

pub fn github_scope(
    env: EnvironmentId,
    id: ProjectId,
    dir: PathBuf,
    remote: Remote,
) -> Result<ProjectScope, ApiError> {
    match remote {
        Remote::GitHub(repo) => Ok(ProjectScope { id, dir, repo }),
        Remote::GitLab(_) => Err(ApiError::invalid(
            env,
            "this action is not available for GitLab projects yet",
        )),
    }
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
        PrFailureClass::GhLoggedOut => signed_out_message(),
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
