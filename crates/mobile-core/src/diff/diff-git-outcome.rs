use markhor_contract::git_action::GitActionReply;
use markhor_contract::reply::ErrorCode;

use crate::wire::wire_redact::without_secrets;
use crate::wire::wire_result::{ApiResult, Failure};

/* the tap chosen; Ask defers to server */
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum GitAnswer {
    Ask,
    Confirmed,
    BranchOff,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum GitOutcome {
    Done,
    Nothing,
    NeedsConfirm { question: String },
}

/* the (confirmed, branch_off) pair for the wire */
pub fn flags(answer: GitAnswer) -> (bool, bool) {
    (
        answer == GitAnswer::Confirmed,
        answer == GitAnswer::BranchOff,
    )
}

pub fn outcome(result: ApiResult<GitActionReply>) -> ApiResult<GitOutcome> {
    match result {
        Ok(reply) if reply.done => Ok(GitOutcome::Done),
        Ok(_) => Ok(GitOutcome::Nothing),
        Err(Failure::Rejected { error, .. }) if error.error == ErrorCode::ConfirmRequired => {
            Ok(GitOutcome::NeedsConfirm {
                question: without_secrets(&error.message),
            })
        }
        Err(failure) => Err(failure),
    }
}

#[cfg(test)]
#[path = "diff-git-outcome-tests.rs"]
mod tests;
