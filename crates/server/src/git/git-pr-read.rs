use std::path::Path;

use serde_json::Value;
use zenro_contract::git_status::{ChecksSummary, PrState, PrSummary};
use zenro_contract::reply::ErrorCode;

use crate::git::action_run::refuse;
use crate::git::command::{READ_STEP, Tool, run};
use crate::op_error::OpError;

const FIELDS: &str = "number,url,state,isDraft,statusCheckRollup";
const FAILED: &[&str] = &[
    "FAILURE",
    "TIMED_OUT",
    "CANCELLED",
    "ACTION_REQUIRED",
    "STARTUP_FAILURE",
    "ERROR",
];
const PENDING: &[&str] = &[
    "PENDING",
    "EXPECTED",
    "QUEUED",
    "IN_PROGRESS",
    "WAITING",
    "REQUESTED",
];

/* None only when gh says the branch has no PR; any other failure is an error */
pub async fn find_pr(dir: &Path, branch: &str) -> Result<Option<PrSummary>, OpError> {
    let args = ["pr", "view", branch, "--json", FIELDS];
    let output = run(Tool::Gh, dir, &args, READ_STEP).await?;

    if output.success {
        return parse_pr(&output.stdout).map(Some);
    }

    if output
        .stderr
        .to_lowercase()
        .contains("no pull requests found")
    {
        return Ok(None);
    }

    Err(refuse(Tool::Gh, dir, &args, &output).await)
}

pub fn parse_pr(text: &str) -> Result<PrSummary, OpError> {
    let value: Value = serde_json::from_str(text)
        .map_err(|error| OpError::rejected(ErrorCode::GitFailed, format!("gh pr view: {error}")))?;
    let number = value["number"].as_u64().unwrap_or_default();
    let url = value["url"].as_str().unwrap_or_default().to_owned();

    if number == 0 || url.is_empty() {
        return Err(OpError::rejected(
            ErrorCode::GitFailed,
            "gh pr view printed no number or url",
        ));
    }

    Ok(PrSummary {
        number,
        url,
        state: Some(state_of(&value)),
        checks: Some(summarize_checks(&value["statusCheckRollup"])),
    })
}

fn state_of(value: &Value) -> PrState {
    match value["state"].as_str() {
        Some("MERGED") => PrState::Merged,
        Some("CLOSED") => PrState::Closed,
        _ if value["isDraft"].as_bool() == Some(true) => PrState::Draft,
        _ => PrState::Open,
    }
}

/* failing beats pending beats passing; empty is no checks */
pub fn summarize_checks(rollup: &Value) -> ChecksSummary {
    let Some(items) = rollup.as_array().filter(|items| !items.is_empty()) else {
        return ChecksSummary::NoChecks;
    };
    let words = |item: &Value| -> Vec<String> {
        ["conclusion", "state", "status"]
            .iter()
            .filter_map(|key| item[*key].as_str())
            .map(str::to_uppercase)
            .collect()
    };
    let verdicts: Vec<Vec<String>> = items.iter().map(words).collect();
    let any = |list: &[&str]| {
        verdicts
            .iter()
            .any(|each| each.iter().any(|word| list.contains(&word.as_str())))
    };

    if any(FAILED) {
        return ChecksSummary::Failing;
    }

    /* a finished run has a conclusion, so its COMPLETED status is not pending */
    let unfinished = verdicts
        .iter()
        .any(|each| each.iter().any(|word| PENDING.contains(&word.as_str())));

    if unfinished {
        return ChecksSummary::Pending;
    }

    ChecksSummary::Passing
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_failed_check_wins_over_a_pending_one() {
        let rollup = json!([
            { "__typename": "CheckRun", "status": "IN_PROGRESS", "conclusion": "" },
            { "__typename": "CheckRun", "status": "COMPLETED", "conclusion": "FAILURE" },
        ]);

        assert_eq!(summarize_checks(&rollup), ChecksSummary::Failing);
    }

    #[test]
    fn a_queued_run_and_a_pending_status_are_pending() {
        let run = json!([{ "status": "QUEUED", "conclusion": "" }]);
        let status = json!([{ "__typename": "StatusContext", "state": "PENDING" }]);

        assert_eq!(summarize_checks(&run), ChecksSummary::Pending);
        assert_eq!(summarize_checks(&status), ChecksSummary::Pending);
    }

    #[test]
    fn finished_green_runs_pass_and_no_rollup_is_no_checks() {
        let rollup = json!([
            { "status": "COMPLETED", "conclusion": "SUCCESS" },
            { "__typename": "StatusContext", "state": "SUCCESS" },
        ]);

        assert_eq!(summarize_checks(&rollup), ChecksSummary::Passing);
        assert_eq!(summarize_checks(&json!([])), ChecksSummary::NoChecks);
        assert_eq!(summarize_checks(&Value::Null), ChecksSummary::NoChecks);
    }

    #[test]
    fn a_draft_open_pr_reads_as_draft_and_a_merged_one_as_merged() {
        let draft = r#"{"number":3,"url":"https://github.com/z/r/pull/3","state":"OPEN","isDraft":true,"statusCheckRollup":[]}"#;
        let merged = r#"{"number":3,"url":"https://github.com/z/r/pull/3","state":"MERGED","isDraft":false,"statusCheckRollup":[]}"#;

        assert_eq!(parse_pr(draft).unwrap().state, Some(PrState::Draft));
        assert_eq!(parse_pr(merged).unwrap().state, Some(PrState::Merged));
    }

    #[test]
    fn a_reply_without_a_number_is_an_error_not_a_pr() {
        assert!(parse_pr(r#"{"url":"https://x"}"#).is_err());
    }
}
