use markhor_contract::event::ApprovalStatus;
use markhor_contract::reply::ErrorCode;
use markhor_contract::write::Decision;

use crate::op_error::OpError;

pub fn status_text(status: ApprovalStatus) -> &'static str {
    match status {
        ApprovalStatus::Pending => "pending",
        ApprovalStatus::Allowed => "allowed",
        ApprovalStatus::Denied => "denied",
        ApprovalStatus::Expired => "expired",
    }
}

pub fn parse_approval_status(text: &str) -> Result<ApprovalStatus, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("unknown stored approval status {text}")))
}

pub fn decided_status(decision: Decision) -> ApprovalStatus {
    match decision {
        Decision::Allow => ApprovalStatus::Allowed,
        Decision::Deny => ApprovalStatus::Denied,
    }
}

/* only the first answer resolves; repeats replay */
pub fn settled_reply(
    stored: ApprovalStatus,
    decision: Decision,
) -> Result<ApprovalStatus, OpError> {
    if stored == decided_status(decision) {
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
            settled_reply(ApprovalStatus::Allowed, Decision::Allow).ok(),
            Some(ApprovalStatus::Allowed)
        );
        assert_eq!(
            settled_reply(ApprovalStatus::Denied, Decision::Deny).ok(),
            Some(ApprovalStatus::Denied)
        );
    }

    #[test]
    fn a_different_answer_or_an_expired_approval_is_rejected() {
        for (stored, decision) in [
            (ApprovalStatus::Allowed, Decision::Deny),
            (ApprovalStatus::Denied, Decision::Allow),
            (ApprovalStatus::Expired, Decision::Allow),
            (ApprovalStatus::Expired, Decision::Deny),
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
