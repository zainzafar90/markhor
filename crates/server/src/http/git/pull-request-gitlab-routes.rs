use std::path::Path;

use markhor_contract::ids::{EnvironmentId, ProjectId};
use markhor_contract::pull_request_detail::PrDetail;
use markhor_contract::pull_request_facts::{PR_LIST_PAGE, PrFailure, PrFailureClass, PrSection};
use markhor_contract::pull_request_list::{PrList, PrListFilter};
use markhor_contract::reply::ErrorCode;

use crate::http::error::ApiError;
use crate::http::pull_request_route_input::failure_error;
use crate::pull_request::failure::failure;
use crate::pull_request::gitlab_read::{list, view};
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
    project: &str,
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
        repo: project.to_owned(),
        rows,
        next_cursor: more.then(|| (cursor + size).to_string()),
        stacks: Vec::new(),
    })
}

/* header only, sections unread */
pub async fn gitlab_detail(
    env: EnvironmentId,
    dir: &Path,
    project: &str,
    number: u64,
) -> Result<PrDetail, ApiError> {
    let header = view(dir, project, number)
        .await
        .map_err(|failed| glab_error(env, failed))?;
    let unread = || failure(PrFailureClass::GhUnreachable);

    Ok(PrDetail {
        environment_id: env,
        header,
        checks: PrSection::Failed(unread()),
        conversation: PrSection::Failed(unread()),
        files: PrSection::Failed(unread()),
    })
}
