use markhor_contract::git_status::ChecksSummary;
use markhor_contract::pull_request_detail::{PrCheck, PrCheckState, PrChecks};
use markhor_contract::pull_request_facts::{PrCut, PrFailure};

use crate::git::pr_read::valid_oid;
use crate::pull_request::assess::Viewer;
use crate::pull_request::checks_shape::{Context, Envelope, Pull};
use crate::pull_request::json::unreadable;
use crate::pull_request::text::clean;
use crate::pull_request::time::duration_ms;
use crate::pull_request::view::https_path;

pub const QUERY: &str = "query($owner:String!,$name:String!,$number:Int!,$after:String){repository(owner:$owner,name:$name){pullRequest(number:$number){headRefOid viewerDidAuthor viewerLatestReviewRequest{id} commits(last:1){nodes{commit{statusCheckRollup{contexts(first:100,after:$after){totalCount pageInfo{hasNextPage endCursor} nodes{__typename ... on CheckRun{name status conclusion detailsUrl startedAt completedAt isRequired(pullRequestNumber:$number)} ... on StatusContext{context state targetUrl isRequired(pullRequestNumber:$number)}}}}}}}}}}";

const NAME_CAP: usize = 200;

#[derive(serde::Serialize)]
pub struct ChecksRead {
    pub checks: PrChecks,
    pub viewer: Viewer,
}

pub fn parse_pull(text: &str) -> Result<Pull, PrFailure> {
    let envelope: Envelope =
        serde_json::from_str(text).map_err(|error| unreadable("checks", error))?;

    envelope
        .data
        .and_then(|data| data.repository)
        .and_then(|repository| repository.pull_request)
        .ok_or_else(|| unreadable("checks", "no pull request in the reply"))
}

#[cfg(test)]
pub fn parse_checks(text: &str) -> Result<ChecksRead, PrFailure> {
    build_checks(parse_pull(text)?)
}

pub fn build_checks(pull: Pull) -> Result<ChecksRead, PrFailure> {
    if !valid_oid(&pull.head) {
        return Err(unreadable("checks", "head is not a full commit id"));
    }

    let viewer = Viewer {
        authored: pull.authored,
        requested: pull.requested.map(|asked| asked.is_some()),
    };

    let contexts = pull
        .commits
        .nodes
        .into_iter()
        .next()
        .and_then(|node| node.commit.rollup)
        .map(|rollup| rollup.contexts);

    let (total, nodes) = contexts.map_or((0, Vec::new()), |each| (each.total, each.nodes));
    let mut checks: Vec<PrCheck> = nodes.into_iter().map(check_of).collect();
    let states: Vec<PrCheckState> = checks.iter().map(|check| check.state).collect();
    let shown = u32::try_from(checks.len()).unwrap_or(u32::MAX);

    checks.sort_by_key(|check| order(check.state));

    let cut = PrCut {
        shown,
        total: total.max(shown),
    };

    Ok(ChecksRead {
        checks: PrChecks {
            head_sha: pull.head,
            summary: summarize_read(&states, cut),
            checks,
            cut,
        },
        viewer,
    })
}

/* a cut list is never passing */
fn summarize_read(states: &[PrCheckState], cut: PrCut) -> ChecksSummary {
    match summarize(states) {
        ChecksSummary::Passing if cut.total > cut.shown => ChecksSummary::Pending,
        other => other,
    }
}

fn order(state: PrCheckState) -> u8 {
    match state {
        PrCheckState::Failing => 0,
        PrCheckState::Pending => 1,
        _ => 2,
    }
}

fn check_of(context: Context) -> PrCheck {
    match context {
        Context::CheckRun {
            name,
            status,
            conclusion,
            url,
            started,
            completed,
            required,
        } => {
            let details_url = safe_link(url);

            PrCheck {
                name: clean(&name, NAME_CAP).0,
                state: run_state(&status, conclusion.as_deref()),
                required,
                duration_ms: duration_ms(
                    started.as_deref().unwrap_or_default(),
                    completed.as_deref().unwrap_or_default(),
                ),
                rerunnable: details_url.as_deref().is_some_and(is_actions_run),
                details_url,
            }
        }
        Context::StatusContext {
            context,
            state,
            url,
            required,
        } => PrCheck {
            name: clean(&context, NAME_CAP).0,
            state: status_state(&state),
            required,
            duration_ms: None,
            details_url: safe_link(url),
            rerunnable: false,
        },
    }
}

fn run_state(status: &str, conclusion: Option<&str>) -> PrCheckState {
    if status != "COMPLETED" {
        return PrCheckState::Pending;
    }

    match conclusion {
        Some("SUCCESS" | "NEUTRAL") => PrCheckState::Passing,
        Some("SKIPPED") => PrCheckState::Skipped,
        Some("CANCELLED" | "STALE") => PrCheckState::Cancelled,
        _ => PrCheckState::Failing,
    }
}

fn status_state(state: &str) -> PrCheckState {
    match state {
        "SUCCESS" => PrCheckState::Passing,
        "PENDING" | "EXPECTED" => PrCheckState::Pending,
        _ => PrCheckState::Failing,
    }
}

fn safe_link(url: Option<String>) -> Option<String> {
    url.filter(|link| link.starts_with("https://") || link.starts_with("http://"))
        .map(|link| clean(&link, 2048).0)
}

fn is_actions_run(url: &str) -> bool {
    https_path(url).is_some_and(|path| path.contains("/actions/runs/"))
}

/* cancelled counts failing, as the ship bar does */
pub fn summarize(states: &[PrCheckState]) -> ChecksSummary {
    if states.is_empty() {
        return ChecksSummary::NoChecks;
    }

    if states
        .iter()
        .any(|state| matches!(state, PrCheckState::Failing | PrCheckState::Cancelled))
    {
        return ChecksSummary::Failing;
    }

    if states.contains(&PrCheckState::Pending) {
        return ChecksSummary::Pending;
    }

    ChecksSummary::Passing
}

#[cfg(test)]
#[path = "pull-request-checks-tests.rs"]
mod tests;
