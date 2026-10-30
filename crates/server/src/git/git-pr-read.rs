use std::path::Path;

use markhor_contract::git_status::{ChecksSummary, PrState, PrSummary};
use markhor_contract::reply::ErrorCode;
use serde_json::Value;

use crate::git::pr_query::read_pr_text;
use crate::op_error::OpError;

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
    read_pr_text(dir, branch, None)
        .await?
        .map(|text| parse_pr(&text))
        .transpose()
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
        head: head_of(&value).map(str::to_owned),
    })
}

pub fn valid_oid(text: &str) -> bool {
    matches!(text.len(), 40 | 64) && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/* not a full commit id means unknown */
pub fn head_of(value: &Value) -> Option<&str> {
    value["headRefOid"].as_str().filter(|head| valid_oid(head))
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
    fn only_full_hex_commit_ids_are_valid() {
        assert!(valid_oid(&"a".repeat(40)));
        assert!(!valid_oid("abc123"));
        assert!(!valid_oid(&"g".repeat(40)));
    }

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
