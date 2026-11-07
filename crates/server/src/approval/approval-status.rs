use markhor_contract::adapter::ApprovalAnswer;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::reply::ErrorCode;

use crate::approval::answer::answer_status;

use crate::op_error::OpError;

pub fn status_text(status: ApprovalStatus) -> &'static str {
    match status {
        ApprovalStatus::Pending => "pending",
        ApprovalStatus::Allowed => "allowed",
        ApprovalStatus::AllowedSession => "allowed_session",
        ApprovalStatus::Denied => "denied",
        ApprovalStatus::Expired => "expired",
    }
}

pub fn parse_approval_status(text: &str) -> Result<ApprovalStatus, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("unknown stored approval status {text}")))
}

/* only the first answer resolves; repeats replay */
pub fn settled_reply(
    stored: ApprovalStatus,
    answer: ApprovalAnswer,
) -> Result<ApprovalStatus, OpError> {
    if stored == answer_status(answer) {
        return Ok(stored);
    }

    Err(OpError::rejected(
        ErrorCode::ApprovalResolved,
        format!("approval was already {}", status_text(stored)),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_answer_replays() {
        assert_eq!(
            settled_reply(ApprovalStatus::Allowed, ApprovalAnswer::Allow).ok(),
            Some(ApprovalStatus::Allowed)
        );
        assert_eq!(
            settled_reply(ApprovalStatus::AllowedSession, ApprovalAnswer::AllowSession).ok(),
            Some(ApprovalStatus::AllowedSession)
        );
        assert_eq!(
            settled_reply(ApprovalStatus::Denied, ApprovalAnswer::Deny).ok(),
            Some(ApprovalStatus::Denied)
        );
    }

    #[test]
    fn a_different_answer_or_an_expired_approval_is_rejected() {
        for (stored, decision) in [
            (ApprovalStatus::Allowed, ApprovalAnswer::Deny),
            (ApprovalStatus::Allowed, ApprovalAnswer::AllowSession),
            (ApprovalStatus::Denied, ApprovalAnswer::Allow),
            (ApprovalStatus::Expired, ApprovalAnswer::Allow),
            (ApprovalStatus::Expired, ApprovalAnswer::Deny),
        ] {
            let error = settled_reply(stored, decision)
                .err()
                .map(|error| error.code());

            assert_eq!(error, Some(ErrorCode::ApprovalResolved));
        }
    }

    #[test]
    fn stored_status_text_round_trips() {
        for status in [
            ApprovalStatus::Pending,
            ApprovalStatus::Allowed,
            ApprovalStatus::AllowedSession,
            ApprovalStatus::Denied,
            ApprovalStatus::Expired,
        ] {
            assert_eq!(
                parse_approval_status(status_text(status)).ok(),
                Some(status)
            );
        }
    }
}
