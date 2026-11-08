use markhor_contract::git_action::GitMergeBody;
use markhor_contract::git_status::ChecksSummary;
use markhor_contract::reply::ErrorCode;

use crate::git::pr_target::PrTarget;
use crate::op_error::OpError;

pub fn no_pr_for_branch() -> OpError {
    OpError::rejected(
        ErrorCode::PrNotFound,
        "this branch has no pull request on GitHub. Refresh and look again.",
    )
}

/* live PR must be the one seen */
pub fn require_seen_number(target: &PrTarget, body: &GitMergeBody) -> Result<(), OpError> {
    if target.summary.number == body.pr_number {
        return Ok(());
    }

    Err(OpError::rejected(
        ErrorCode::PrNotFound,
        format!(
            "pull request #{} is not this branch's pull request any more. Refresh and look again.",
            body.pr_number
        ),
    ))
}

fn rank(checks: Option<ChecksSummary>) -> u8 {
    match checks {
        Some(ChecksSummary::Failing) => 2,
        Some(ChecksSummary::Pending) => 1,
        _ => 0,
    }
}

/* a yes covers seen checks, not worse */
pub fn require_checks_not_worse(
    body: &GitMergeBody,
    now: Option<ChecksSummary>,
) -> Result<(), OpError> {
    if body.checks.is_none() || rank(now) <= rank(body.checks) {
        return Ok(());
    }

    let state = match now {
        Some(ChecksSummary::Failing) => "failing",
        _ => "still running",
    };

    Err(OpError::rejected(
        ErrorCode::ConfirmRequired,
        format!("Checks are {state} now, not as you saw them. Look again before merging."),
    ))
}

#[cfg(test)]
mod tests {
    use markhor_contract::git_status::PrSummary;

    use super::*;
    use crate::pull_request::write_stop::require_head;

    fn target(number: u64, head: &str) -> PrTarget {
        PrTarget {
            summary: PrSummary {
                number,
                url: format!("https://github.com/z/r/pull/{number}"),
                state: None,
                checks: None,
                head: Some(head.to_owned()),
            },
            branch: "feature".to_owned(),
            head: head.to_owned(),
        }
    }

    fn body(number: u64, head: &str) -> GitMergeBody {
        GitMergeBody {
            pr_number: number,
            head: head.to_owned(),
            confirmed: false,
            method: None,
            checks: None,
        }
    }

    #[test]
    fn worse_checks_than_seen_need_a_new_yes() {
        let seen = |checks| GitMergeBody {
            checks,
            ..body(7, "a")
        };
        let pending = Some(ChecksSummary::Pending);
        let failing = Some(ChecksSummary::Failing);
        let passing = Some(ChecksSummary::Passing);

        assert!(require_checks_not_worse(&seen(pending), failing).is_err());
        assert!(require_checks_not_worse(&seen(passing), pending).is_err());
        assert!(require_checks_not_worse(&seen(pending), pending).is_ok());
        assert!(require_checks_not_worse(&seen(failing), pending).is_ok());
        assert!(require_checks_not_worse(&seen(None), failing).is_ok());
    }

    #[test]
    fn another_pr_number_is_pr_not_found() {
        let refused = require_seen_number(&target(8, "a"), &body(7, "a")).unwrap_err();

        assert_eq!(refused.code(), ErrorCode::PrNotFound);
        assert!(require_seen_number(&target(7, "a"), &body(7, "a")).is_ok());
    }

    #[test]
    fn another_head_is_pr_head_moved() {
        let refused = require_head("b", &body(7, "a").head).unwrap_err();

        assert_eq!(refused.code(), ErrorCode::PrHeadMoved);
        assert!(require_head("a", &body(7, "a").head).is_ok());
    }
}
