use std::path::Path;
use std::time::Instant;

use markhor_contract::ids::{EnvironmentId, ProjectId};
use markhor_contract::pull_request_detail::{PrChecks, PrDetail};
use markhor_contract::pull_request_facts::{PR_LIST_PAGE, PrFailure, PrFailureClass, PrSection};
use markhor_contract::pull_request_list::{PrList, PrListFilter};
use markhor_contract::reply::ErrorCode;

use crate::http::error::ApiError;
use crate::http::pull_request_route_input::failure_error;
use crate::pull_request::gitlab_args::{
    GitlabProject, LIST_PAGE, page_of, probe_page, unsupported_filter,
};
use crate::pull_request::gitlab_checks::{CHECKS_BUDGET, checks};
use crate::pull_request::gitlab_read::{conversation, files, list, view_pipeline};

/* message_of names gh, so glab gets its own */
pub fn glab_error(env: EnvironmentId, failed: PrFailure) -> ApiError {
    if failed.class == PrFailureClass::GhMissing {
        return ApiError::new(
            Some(env),
            ErrorCode::GhMissing,
            "glab is not installed on this machine".to_owned(),
        );
    }

    failure_error(env, failed)
}

pub async fn gitlab_list(
    env: EnvironmentId,
    id: ProjectId,
    dir: &Path,
    project: &GitlabProject,
    filter: &PrListFilter,
    cursor: usize,
) -> Result<PrList, ApiError> {
    let size = PR_LIST_PAGE as usize;

    if let Some(message) = unsupported_filter(filter) {
        return Err(ApiError::invalid(env, message));
    }

    if !cursor.is_multiple_of(size) {
        return Err(ApiError::invalid(env, "cursor is not a page boundary"));
    }

    let (page, skip) = page_of(cursor);
    let rows = list(dir, project, filter, LIST_PAGE, page)
        .await
        .map_err(|failed| glab_error(env, failed))?;
    let end = skip + size;
    let more = match rows.len() {
        len if len > end => true,
        LIST_PAGE if end == LIST_PAGE => probe_next(env, dir, project, filter, page).await?,
        _ => false,
    };
    let rows = rows.into_iter().skip(skip).take(size).collect();

    Ok(PrList {
        environment_id: env,
        project_id: id,
        repo: project.path.clone(),
        rows,
        next_cursor: more.then(|| (cursor + size).to_string()),
        stacks: Vec::new(),
    })
}

/* a full page may be the last one */
async fn probe_next(
    env: EnvironmentId,
    dir: &Path,
    project: &GitlabProject,
    filter: &PrListFilter,
    page: usize,
) -> Result<bool, ApiError> {
    list(dir, project, filter, 1, probe_page(page))
        .await
        .map(|rows| !rows.is_empty())
        .map_err(|failed| glab_error(env, failed))
}

/* sections fail alone */
pub async fn gitlab_detail(
    env: EnvironmentId,
    dir: &Path,
    project: &GitlabProject,
    number: u64,
) -> Result<PrDetail, ApiError> {
    let started = Instant::now();
    let (header, named) = view_pipeline(dir, project, number)
        .await
        .map_err(|failed| glab_error(env, failed))?;
    let left = CHECKS_BUDGET.saturating_sub(started.elapsed());
    let (checks, conversation, files) = tokio::join!(
        checks(dir, project, number, &header.head_sha, named, left),
        conversation(dir, project, &header),
        files(dir, project, &header),
    );

    Ok(PrDetail {
        environment_id: env,
        checks: section(checks),
        conversation: section(conversation),
        files: section(files),
        header,
    })
}

fn section<T>(read: Result<T, PrFailure>) -> PrSection<T> {
    match read {
        Ok(value) => PrSection::Ready(value),
        Err(failed) => PrSection::Failed(failed),
    }
}

/* refresh needs the head first */
pub async fn gitlab_checks(
    env: EnvironmentId,
    dir: &Path,
    project: &GitlabProject,
    number: u64,
) -> Result<PrSection<PrChecks>, ApiError> {
    let started = Instant::now();
    let (header, named) = view_pipeline(dir, project, number)
        .await
        .map_err(|failed| glab_error(env, failed))?;
    let left = CHECKS_BUDGET.saturating_sub(started.elapsed());

    Ok(section(
        checks(dir, project, number, &header.head_sha, named, left).await,
    ))
}
