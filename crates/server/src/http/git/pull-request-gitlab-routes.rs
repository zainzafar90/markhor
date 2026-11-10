use std::path::Path;

use markhor_contract::ids::{EnvironmentId, ProjectId};
use markhor_contract::pull_request_detail::PrDetail;
use markhor_contract::pull_request_facts::{PR_LIST_PAGE, PrFailure, PrFailureClass, PrSection};
use markhor_contract::pull_request_list::{PrList, PrListFilter};
use markhor_contract::reply::ErrorCode;

use crate::http::error::ApiError;
use crate::http::pull_request_route_input::failure_error;
use crate::pull_request::gitlab_args::GitlabProject;
use crate::pull_request::gitlab_read::{checks, conversation, files, list, view};
use crate::pull_request::list::fetch_limit;

/* message_of names gh, so glab gets its own */
fn glab_error(env: EnvironmentId, failed: PrFailure) -> ApiError {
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
    let mut rows = list(dir, project, filter, fetch_limit(cursor))
        .await
        .map_err(|failed| glab_error(env, failed))?;
    let more = rows.len() > cursor + size;

    rows = rows.into_iter().skip(cursor).take(size).collect();

    Ok(PrList {
        environment_id: env,
        project_id: id,
        repo: project.path.clone(),
        rows,
        next_cursor: more.then(|| (cursor + size).to_string()),
        stacks: Vec::new(),
    })
}

/* sections fail alone */
pub async fn gitlab_detail(
    env: EnvironmentId,
    dir: &Path,
    project: &GitlabProject,
    number: u64,
) -> Result<PrDetail, ApiError> {
    let header = view(dir, project, number)
        .await
        .map_err(|failed| glab_error(env, failed))?;
    let (checks, conversation, files) = tokio::join!(
        checks(dir, project, number, &header.head_sha),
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
