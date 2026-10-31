use markhor_contract::pull_request_detail::{PrCheckState, PrChecks, PrHeader};
use markhor_contract::pull_request_facts::PrFailure;

use crate::op_error::OpError;
use crate::pull_request::gh::GH_DEADLINE;
use crate::pull_request::repo::Scope;
use crate::pull_request::write_run::gh_write;

const RUNS_CAP: usize = 20;

/* only the PR's own repo and host; digits, then the end of the id */
pub fn run_id_of(details_url: &str, header_url: &str, number: u64) -> Option<u64> {
    let base = header_url.strip_suffix(&format!("/pull/{number}"))?;

    let rest = details_url
        .strip_prefix(base)?
        .strip_prefix("/actions/runs/")?;

    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (id, tail) = rest.split_at(digits);

    if !matches!(tail.bytes().next(), None | Some(b'/' | b'?' | b'#')) {
        return None;
    }

    id.parse::<u64>().ok().filter(|each| *each > 0)
}

/* failing Actions runs of the shown head, once each */
pub fn failing_runs(checks: &PrChecks, header: &PrHeader) -> Result<Vec<u64>, OpError> {
    let mut ids: Vec<u64> = Vec::new();

    for check in &checks.checks {
        let id = check
            .details_url
            .as_deref()
            .filter(|_| check.rerunnable && check.state == PrCheckState::Failing)
            .and_then(|url| run_id_of(url, &header.url, header.number));

        if let Some(id) = id.filter(|each| !ids.contains(each)) {
            ids.push(id);
        }
    }

    if ids.is_empty() {
        return Err(OpError::invalid(
            "no failing GitHub Actions run can be re-run here; use the check's Details link",
        ));
    }

    if ids.len() > RUNS_CAP {
        return Err(OpError::invalid(
            "too many failing runs to re-run from here; re-run them on GitHub",
        ));
    }

    Ok(ids)
}

/* stops at the first refusal; how many started is still reported */
pub async fn rerun_all(scope: Scope<'_>, ids: &[u64]) -> (usize, Result<(), PrFailure>) {
    let mut started = 0;

    for id in ids {
        let id = id.to_string();

        let args = [
            "run",
            "rerun",
            id.as_str(),
            "--failed",
            "--repo",
            scope.repo,
        ];

        if let Err(failure) = gh_write(scope.dir, &args, None, GH_DEADLINE).await {
            return (started, Err(failure));
        }

        started += 1;
    }

    (started, Ok(()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "https://github.com/zain/site/pull/12";

    #[test]
    fn a_run_id_needs_the_same_repo_host_and_a_whole_number() {
        let at = |url: &str| run_id_of(url, HEADER, 12);

        assert_eq!(
            at("https://github.com/zain/site/actions/runs/9001"),
            Some(9001)
        );

        assert_eq!(
            at("https://github.com/zain/site/actions/runs/9001/job/7"),
            Some(9001)
        );

        assert_eq!(
            at("https://github.com/zain/site/actions/runs/9001?x=1"),
            Some(9001)
        );

        assert_eq!(
            at("https://evil.example.com/zain/site/actions/runs/9001"),
            None
        );

        assert_eq!(at("https://github.com/zain/other/actions/runs/9001"), None);
        assert_eq!(at("https://github.com/zain/site/actions/runs/90a1"), None);
        assert_eq!(at("https://github.com/zain/site/actions/runs/"), None);
        assert_eq!(at("https://github.com/zain/site/actions/runs/0"), None);

        assert_eq!(
            run_id_of("https://github.com/zain/site/actions/runs/1", HEADER, 13),
            None
        );
    }
}
