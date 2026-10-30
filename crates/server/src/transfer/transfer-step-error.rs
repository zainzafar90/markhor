use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;
use crate::peer::client::PeerFailure;

/* what one step of a move can come back with */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepError {
    /* nothing was sent */
    Unreachable(String),
    /* the outcome is unknown: it may have happened */
    NoReply(String),
    /* the machine answered no; nothing changed */
    Refused { code: ErrorCode, message: String },
    /* a bug or a broken reply on this side */
    Broken(String),
}

impl StepError {
    pub fn message(&self) -> &str {
        match self {
            Self::Unreachable(text) | Self::NoReply(text) | Self::Broken(text) => text,
            Self::Refused { message, .. } => message,
        }
    }

    /* the step may have happened, so the move cannot claim either result */
    pub fn is_unknown(&self) -> bool {
        matches!(self, Self::NoReply(_) | Self::Unreachable(_))
    }
}

impl From<OpError> for StepError {
    fn from(error: OpError) -> Self {
        match error {
            OpError::Rejected { code, message, .. } => Self::refused(code, message),
            OpError::Persistence(detail) => Self::NoReply(format!("not confirmed: {detail}")),
        }
    }
}

impl StepError {
    /* an unconfirmed write or a timed-out tool is unknown, never a no */
    pub fn refused(code: ErrorCode, message: String) -> Self {
        match code {
            ErrorCode::PersistenceFailed | ErrorCode::PeerNoReply | ErrorCode::GitTimeout => {
                Self::NoReply(message)
            }
            ErrorCode::PeerUnreachable => Self::Unreachable(message),
            code => Self::Refused { code, message },
        }
    }

    pub fn from_failure(name: &str, failure: PeerFailure) -> Self {
        match failure {
            PeerFailure::Unreachable(detail) => {
                tracing::info!(peer = name, %detail, "transfer peer unreachable");

                Self::Unreachable(format!("{name} is offline or asleep"))
            }
            PeerFailure::NoReply(detail) => {
                tracing::warn!(peer = name, %detail, "transfer peer gave no reply");

                Self::NoReply(format!("{name} did not answer in time"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unconfirmed_write_or_timeout_is_unknown_and_a_plain_no_is_not() {
        for code in [
            ErrorCode::PersistenceFailed,
            ErrorCode::PeerNoReply,
            ErrorCode::GitTimeout,
        ] {
            assert!(
                StepError::refused(code, "x".to_owned()).is_unknown(),
                "{code:?}"
            );
        }

        assert!(!StepError::refused(ErrorCode::MoveRefused, "x".to_owned()).is_unknown());
        assert!(!StepError::refused(ErrorCode::Invalid, "x".to_owned()).is_unknown());
    }
}
