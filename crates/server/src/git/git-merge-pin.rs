use markhor_contract::git_action::GitMergeBody;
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
        }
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
