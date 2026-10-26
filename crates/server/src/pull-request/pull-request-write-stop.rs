use zenro_contract::pull_request_facts::{PrFailure, PrFailureClass};
use zenro_contract::reply::ErrorCode;

use crate::op_error::OpError;

/* a refusal costs nothing; a gh failure may need the PR checked */
#[derive(Debug)]
pub enum WriteStop {
    Refused(OpError),
    Gh(PrFailure),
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

/* a write says what is unknown, never "could not be read" */
pub fn write_message(class: PrFailureClass) -> Option<&'static str> {
    match class {
        PrFailureClass::GhUnreachable => {
            Some("GitHub did not take the change. Check the pull request before sending it again.")
        }
        PrFailureClass::GhTimeout => Some(
            "gh took too long; the outcome is unknown. Check the pull request before sending it again.",
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timeout_message_says_the_outcome_is_unknown() {
        let text = write_message(PrFailureClass::GhTimeout).unwrap();

        assert!(text.contains("outcome is unknown"));
        assert!(write_message(PrFailureClass::GhLoggedOut).is_none());
    }
}
