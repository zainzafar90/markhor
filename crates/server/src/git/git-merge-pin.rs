use zenro_contract::git_action::GitMergeBody;
use zenro_contract::reply::ErrorCode;

use crate::git::pr_target::PrTarget;
use crate::op_error::OpError;

pub fn no_pr_for_branch() -> OpError {
    OpError::rejected(
        ErrorCode::PrNotFound,
        "this branch has no pull request on GitHub. Refresh and look again.",
    )
}

/* the branch's live PR must be the one the user saw */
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

/* checks and the diff were read for the seen head, not a newer one */
pub fn require_seen_head(live_head: &str, body: &GitMergeBody) -> Result<(), OpError> {
    if live_head == body.head {
        return Ok(());
    }

    Err(OpError::rejected(
        ErrorCode::PrHeadMoved,
        "the pull request has new commits since you looked. Refresh and check it again.",
    ))
}

#[cfg(test)]
mod tests {
    use zenro_contract::git_status::PrSummary;

    use super::*;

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
        let refused = require_seen_head("b", &body(7, "a")).unwrap_err();

        assert_eq!(refused.code(), ErrorCode::PrHeadMoved);
        assert!(require_seen_head("a", &body(7, "a")).is_ok());
    }
}
