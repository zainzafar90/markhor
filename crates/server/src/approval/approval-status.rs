use markhor_contract::adapter::ApprovalAnswer;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::reply::ErrorCode;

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
    asked_session: bool,
) -> Result<ApprovalStatus, OpError> {
    let replays = match (stored, answer) {
        (ApprovalStatus::Allowed, ApprovalAnswer::Allow) => !asked_session,
        (ApprovalStatus::Allowed, ApprovalAnswer::AllowSession) => asked_session,
        (ApprovalStatus::AllowedSession, ApprovalAnswer::AllowSession) => true,
        (ApprovalStatus::Denied, ApprovalAnswer::Deny) => true,
        _ => false,
    };

    if replays {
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
            settled_reply(ApprovalStatus::Allowed, ApprovalAnswer::Allow, false).ok(),
            Some(ApprovalStatus::Allowed)
        );
        assert_eq!(
            settled_reply(
                ApprovalStatus::AllowedSession,
                ApprovalAnswer::AllowSession,
                true
            )
            .ok(),
            Some(ApprovalStatus::AllowedSession)
        );
        assert_eq!(
            settled_reply(ApprovalStatus::Denied, ApprovalAnswer::Deny, false).ok(),
            Some(ApprovalStatus::Denied)
        );
    }

    #[test]
    fn a_session_grant_replays_whether_or_not_it_was_confirmed() {
        for stored in [ApprovalStatus::Allowed, ApprovalStatus::AllowedSession] {
            assert_eq!(
                settled_reply(stored, ApprovalAnswer::AllowSession, true).ok(),
                Some(stored)
            );
        }
    }

    #[test]
    fn a_different_answer_or_an_expired_approval_is_rejected() {
        for (stored, decision, asked) in [
            (ApprovalStatus::Allowed, ApprovalAnswer::Deny, false),
            (ApprovalStatus::Allowed, ApprovalAnswer::AllowSession, false),
            (ApprovalStatus::Allowed, ApprovalAnswer::Allow, true),
            (ApprovalStatus::Denied, ApprovalAnswer::Allow, false),
            (ApprovalStatus::Expired, ApprovalAnswer::Allow, false),
            (ApprovalStatus::Expired, ApprovalAnswer::Deny, false),
        ] {
            let error = settled_reply(stored, decision, asked)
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
