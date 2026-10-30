use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};
use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;

/* refusal is free; gh failure needs checking */
#[derive(Debug)]
pub enum WriteStop {
    Refused(OpError),
    Gh(PrFailure),
    Partial { started: usize, failure: PrFailure },
}

impl From<OpError> for WriteStop {
    fn from(error: OpError) -> Self {
        Self::Refused(error)
    }
}

impl From<PrFailure> for WriteStop {
    fn from(failure: PrFailure) -> Self {
        Self::Gh(failure)
    }
}

pub fn head_moved() -> OpError {
    OpError::rejected(
        ErrorCode::PrHeadMoved,
        "the pull request has new commits since you looked. Refresh and check it again.",
    )
}

pub fn require_head(live: &str, seen: &str) -> Result<(), OpError> {
    if live == seen {
        return Ok(());
    }

    Err(head_moved())
}

/* writes report unknown outcomes, never unreadable */
pub fn write_message(class: PrFailureClass) -> Option<&'static str> {
    match class {
        PrFailureClass::GhUnreachable => Some(
            "The connection failed; the outcome is unknown. Check the pull request before sending it again.",
        ),
        PrFailureClass::GhTimeout => Some(
            "gh took too long; the outcome is unknown. Check the pull request before sending it again.",
        ),
        _ => None,
    }
}

pub fn partial_message(started: usize, class: PrFailureClass) -> String {
    let reason = write_message(class).unwrap_or("gh stopped before all runs could be started.");

    format!("{started} runs already started. {reason} Check the remaining runs before retrying.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_rerun_names_the_runs_already_started_and_the_unknown_remainder() {
        let text = partial_message(2, PrFailureClass::GhTimeout);

        assert!(text.contains("2 runs already started"));
        assert!(text.contains("outcome is unknown"));
    }

    #[test]
    fn a_connection_failure_never_claims_the_write_did_not_land() {
        let text = write_message(PrFailureClass::GhUnreachable).unwrap();

        assert!(text.contains("outcome is unknown"));
        assert!(!text.contains("did not take"));
    }

    #[test]
    fn a_timeout_message_says_the_outcome_is_unknown() {
        let text = write_message(PrFailureClass::GhTimeout).unwrap();

        assert!(text.contains("outcome is unknown"));
        assert!(write_message(PrFailureClass::GhLoggedOut).is_none());
    }
}
