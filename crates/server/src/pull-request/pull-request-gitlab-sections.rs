/* shapes from T3 Code (MIT): source-control-gitlab/src/server/GitLabPullRequestCli.ts */
use markhor_contract::git_status::ChecksSummary;
use markhor_contract::pull_request_detail::{PrCheck, PrCheckState, PrChecks};
use markhor_contract::pull_request_facts::{PrCut, PrFailure};
use serde::Deserialize;

use crate::git::pr_read::valid_oid;
use crate::pull_request::checks::summarize;
use crate::pull_request::json::unreadable;
use crate::pull_request::text::clean;

/* gitlab caps a page at 100 */
pub const CHECK_CAP: usize = 100;
/* gitlab 15.7-17.10 fail above 30 */
pub const FILE_PAGE: usize = 30;
const NAME_CAP: usize = 200;

pub fn encoded(project: &str) -> String {
    project.replace('/', "%2F")
}

pub fn pipelines_path(project: &str, number: u64) -> String {
    format!(
        "projects/{}/merge_requests/{number}/pipelines?per_page=1",
        encoded(project)
    )
}

pub fn jobs_path(project: &str, pipeline: u64) -> String {
    format!(
        "projects/{}/pipelines/{pipeline}/jobs?per_page={CHECK_CAP}",
        encoded(project)
    )
}

/* one row past the full page */
pub fn jobs_probe_path(project: &str, pipeline: u64) -> String {
    format!(
        "projects/{}/pipelines/{pipeline}/jobs?per_page=1&page={}",
        encoded(project),
        CHECK_CAP + 1
    )
}

pub fn diffs_path(project: &str, number: u64) -> String {
    format!(
        "projects/{}/merge_requests/{number}/diffs?per_page={FILE_PAGE}",
        encoded(project)
    )
}

#[derive(Deserialize)]
pub struct Pipeline {
    pub id: u64,
    #[serde(default)]
    pub project_id: Option<u64>,
    #[serde(default)]
    sha: Option<String>,
    #[serde(default, rename = "ref")]
    git_ref: Option<String>,
}

impl Pipeline {
    /* merged-result and train refs carry a temporary commit */
    pub fn is_stale_for(&self, head: &str) -> bool {
        let temporary = self.git_ref.as_deref().is_none_or(|git_ref| {
            git_ref.starts_with("refs/merge-requests/")
                && (git_ref.ends_with("/merge") || git_ref.ends_with("/train"))
        });
        let current = self
            .sha
            .as_deref()
            .is_some_and(|sha| sha.eq_ignore_ascii_case(head));

        !current && !temporary
    }
}

/* newest only; sha match */
pub fn head_pipeline(text: &str, head: &str) -> Result<Option<(u64, Option<u64>)>, PrFailure> {
    let pipelines: Vec<Pipeline> =
        serde_json::from_str(text).map_err(|error| unreadable("mr pipelines", error))?;

    Ok(pipelines
        .into_iter()
        .next()
        .filter(|pipeline| {
            pipeline
                .sha
                .as_deref()
                .is_some_and(|sha| sha.eq_ignore_ascii_case(head))
        })
        .map(|pipeline| (pipeline.id, pipeline.project_id)))
}

#[derive(Deserialize)]
struct Job {
    name: String,
    status: String,
    #[serde(default)]
    allow_failure: bool,
    #[serde(default)]
    web_url: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
}

/* a blocking manual job holds the pipeline */
fn job_state(status: &str, allow_failure: bool) -> PrCheckState {
    match status {
        "manual" if !allow_failure => PrCheckState::Pending,
        "success" => PrCheckState::Passing,
        "failed" => PrCheckState::Failing,
        "canceled" | "canceling" => PrCheckState::Cancelled,
        "skipped" | "manual" => PrCheckState::Skipped,
        _ => PrCheckState::Pending,
    }
}

fn order(state: PrCheckState) -> u8 {
    match state {
        PrCheckState::Failing => 0,
        PrCheckState::Pending => 1,
        _ => 2,
    }
}

fn check_of(job: Job) -> PrCheck {
    let state = job_state(&job.status, job.allow_failure);

    PrCheck {
        name: clean(&job.name, NAME_CAP).0,
        state,
        required: Some(!job.allow_failure),
        duration_ms: job
            .duration
            .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
            .map(|seconds| (seconds * 1000.0) as u64),
        details_url: job
            .web_url
            .filter(|link| link.starts_with("https://") || link.starts_with("http://"))
            .map(|link| clean(&link, 2048).0),
        rerunnable: false,
    }
}

pub fn empty_checks(head: &str) -> PrChecks {
    PrChecks {
        head_sha: head.to_owned(),
        summary: ChecksSummary::NoChecks,
        checks: Vec::new(),
        cut: PrCut { shown: 0, total: 0 },
    }
}

pub fn job_rows(text: &str) -> Result<usize, PrFailure> {
    serde_json::from_str::<Vec<serde::de::IgnoredAny>>(text)
        .map(|rows| rows.len())
        .map_err(|error| unreadable("mr jobs", error))
}

/* whether a row follows the page read */
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Next {
    Unknown,
    Row,
}

#[cfg(test)]
pub fn checks_of(text: &str, head: &str) -> Result<PrChecks, PrFailure> {
    checks_after(text, head, Next::Unknown)
}

pub fn checks_after(text: &str, head: &str, next: Next) -> Result<PrChecks, PrFailure> {
    if !valid_oid(head) {
        return Err(unreadable("mr checks", "head is not a full commit id"));
    }

    let jobs: Vec<Job> =
        serde_json::from_str(text).map_err(|error| unreadable("mr jobs", error))?;
    let more = jobs.len() > CHECK_CAP || next == Next::Row;
    let mut checks: Vec<PrCheck> = jobs.into_iter().take(CHECK_CAP).map(check_of).collect();
    let states: Vec<PrCheckState> = checks.iter().map(|check| check.state).collect();
    let shown = u32::try_from(checks.len()).unwrap_or(u32::MAX);
    let cut = PrCut {
        shown,
        total: shown + u32::from(more),
    };
    /* a cut list is never passing */
    let summary = match summarize(&states) {
        ChecksSummary::Passing if more => ChecksSummary::Pending,
        other => other,
    };

    checks.sort_by_key(|check| order(check.state));

    Ok(PrChecks {
        head_sha: head.to_owned(),
        summary,
        checks,
        cut,
    })
}
