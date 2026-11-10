use std::path::Path;
use std::time::Duration;

use markhor_contract::pull_request_detail::PrChecks;
use markhor_contract::pull_request_facts::PrFailure;

use crate::pull_request::deadline::within;
use crate::pull_request::gitlab_args::{GitlabProject, api_args};
use crate::pull_request::gitlab_mr_pipeline::{MrPipeline, confirmed_pipeline};
use crate::pull_request::gitlab_read::read_json;
use crate::pull_request::gitlab_sections::{
    CHECK_CAP, Next, checks_after, empty_checks, job_rows, jobs_path, jobs_probe_path,
    pipelines_path,
};

/* fits inside the client's 25 s detail deadline */
pub const CHECKS_BUDGET: Duration = Duration::from_secs(20);

/* fork pipelines live in the source project */
fn pipeline_project(project: &GitlabProject, owner: Option<u64>) -> String {
    owner.map_or_else(|| project.path.clone(), |id| id.to_string())
}

async fn jobs_of(
    dir: &Path,
    project: &GitlabProject,
    scope: &str,
    pipeline: u64,
    head: &str,
) -> Result<PrChecks, PrFailure> {
    let text = read_json(dir, &api_args(project, jobs_path(scope, pipeline))).await?;
    let mut next = Next::Unknown;

    if job_rows(&text)? >= CHECK_CAP {
        let probe = read_json(dir, &api_args(project, jobs_probe_path(scope, pipeline))).await?;

        if job_rows(&probe)? > 0 {
            next = Next::Row;
        }
    }

    checks_after(&text, head, next)
}

/* jobs of the merge request's newest pipeline */
pub async fn checks(
    dir: &Path,
    project: &GitlabProject,
    number: u64,
    head: &str,
    named: MrPipeline,
    budget: Duration,
) -> Result<PrChecks, PrFailure> {
    within(
        async {
            let path = pipelines_path(&project.path, number);
            let text = read_json(dir, &api_args(project, path)).await?;
            let Some((pipeline, owner)) = confirmed_pipeline(&text, head, named)? else {
                return Ok(empty_checks(head));
            };
            let scope = pipeline_project(project, owner);

            jobs_of(dir, project, &scope, pipeline, head).await
        },
        budget,
    )
    .await
}
