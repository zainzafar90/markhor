use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::EndReason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnEnd {
    pub status: TurnEndStatus,
    pub error: Option<String>,
    pub reason: Option<EndReason>,
}

impl TurnEnd {
    pub fn new(status: TurnEndStatus, error: Option<String>) -> Self {
        Self {
            status,
            error,
            reason: None,
        }
    }

    pub fn classified(status: TurnEndStatus, error: String, reason: EndReason) -> Self {
        Self {
            status,
            error: Some(error),
            reason: Some(reason),
        }
    }

    /* the reason always precedes its Ended */
    pub fn into_events(self) -> Vec<AdapterEvent> {
        let ended = AdapterEvent::Ended {
            status: self.status,
            error: self.error,
        };

        match self.reason {
            Some(reason) => vec![AdapterEvent::EndReason(reason), ended],
            None => vec![ended],
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TurnFacts {
    pub prompt_written: bool,
    pub saw_stdout: bool,
    pub interrupted: bool,
}

/* exit rules fixed by the runtime doc */
pub fn end_without_result(facts: TurnFacts, timeout: Option<String>) -> TurnEnd {
    if facts.interrupted {
        return TurnEnd::new(TurnEndStatus::Interrupted, None);
    }

    if !facts.prompt_written {
        let error = timeout.unwrap_or_else(|| "prompt never reached the agent".to_owned());

        return TurnEnd::new(TurnEndStatus::Failed, Some(error));
    }

    if facts.saw_stdout {
        let error = timeout.unwrap_or_else(|| "agent exited mid-turn".to_owned());

        return TurnEnd::new(TurnEndStatus::Failed, Some(error));
    }

    let error = timeout.unwrap_or_else(|| "agent exited without output".to_owned());

    TurnEnd::new(TurnEndStatus::Unknown, Some(error))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(prompt_written: bool, saw_stdout: bool, interrupted: bool) -> TurnFacts {
        TurnFacts {
            prompt_written,
            saw_stdout,
            interrupted,
        }
    }

    #[test]
    fn unwritten_prompt_fails() {
        let end = end_without_result(facts(false, true, false), None);

        assert_eq!(end.status, TurnEndStatus::Failed);
        assert_eq!(end.error.as_deref(), Some("prompt never reached the agent"));
    }

    #[test]
    fn seen_output_fails_mid_turn() {
        let end = end_without_result(facts(true, true, false), None);

        assert_eq!(end.status, TurnEndStatus::Failed);
        assert_eq!(end.error.as_deref(), Some("agent exited mid-turn"));
    }

    #[test]
    fn silent_exit_after_prompt_is_unknown() {
        let end = end_without_result(facts(true, false, false), None);

        assert_eq!(end.status, TurnEndStatus::Unknown);
    }

    #[test]
    fn timeouts_keep_the_status_rule_and_their_reason() {
        let silent = end_without_result(facts(true, false, false), Some("no init".into()));
        let started = end_without_result(facts(true, true, false), Some("no init".into()));

        assert_eq!(silent.status, TurnEndStatus::Unknown);
        assert_eq!(started.status, TurnEndStatus::Failed);
        assert_eq!(started.error.as_deref(), Some("no init"));
    }

    #[test]
    fn interrupt_wins() {
        let end = end_without_result(facts(true, true, true), None);

        assert_eq!(end.status, TurnEndStatus::Interrupted);
    }
}
