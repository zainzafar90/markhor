use markhor_contract::adapter::ApprovalAnswer;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::write::Decision;

/* never record a grant the agent lacked */
pub fn effective_answer(decision: Decision, can_allow_session: bool) -> ApprovalAnswer {
    match decision {
        Decision::Allow => ApprovalAnswer::Allow,
        Decision::AllowSession if can_allow_session => ApprovalAnswer::AllowSession,
        Decision::AllowSession => {
            tracing::debug!("allow_session downgraded: the request cannot be remembered");

            ApprovalAnswer::Allow
        }
        Decision::Deny => ApprovalAnswer::Deny,
    }
}

/* a grant waits for the native reply */
pub fn committed_status(answer: ApprovalAnswer) -> ApprovalStatus {
    match answer {
        ApprovalAnswer::Allow | ApprovalAnswer::AllowSession => ApprovalStatus::Allowed,
        ApprovalAnswer::Deny => ApprovalStatus::Denied,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_session_needs_a_rememberable_request() {
        assert_eq!(
            effective_answer(Decision::AllowSession, false),
            ApprovalAnswer::Allow
        );
        assert_eq!(
            effective_answer(Decision::AllowSession, true),
            ApprovalAnswer::AllowSession
        );
    }

    #[test]
    fn plain_decisions_ignore_the_flag() {
        for can in [false, true] {
            assert_eq!(
                effective_answer(Decision::Allow, can),
                ApprovalAnswer::Allow
            );
            assert_eq!(effective_answer(Decision::Deny, can), ApprovalAnswer::Deny);
        }
    }

    #[test]
    fn a_session_grant_commits_as_a_plain_allow() {
        assert_eq!(
            committed_status(ApprovalAnswer::AllowSession),
            ApprovalStatus::Allowed
        );
        assert_eq!(
            committed_status(ApprovalAnswer::Deny),
            ApprovalStatus::Denied
        );
    }
}
