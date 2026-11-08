use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::EndReason;

use crate::bus::Native;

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

    /* the reason goes right before its Ended */
    pub fn into_events(self) -> Vec<AdapterEvent> {
        let ended = AdapterEvent::Ended {
            status: self.status,
            error: self.error,
        };

        self.reason
            .map(AdapterEvent::EndReason)
            .into_iter()
            .chain([ended])
            .collect()
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TurnFacts {
    pub prompt_accepted: bool,
    pub saw_output: bool,
    pub interrupted: bool,
}

/* exit rules fixed by the runtime doc */
pub fn end_without_result(facts: TurnFacts, reason: Option<String>) -> TurnEnd {
    if facts.interrupted {
        return TurnEnd::new(TurnEndStatus::Interrupted, None);
    }

    if !facts.prompt_accepted {
        let error = reason.unwrap_or_else(|| "prompt never reached the agent".to_owned());

        return TurnEnd::new(TurnEndStatus::Failed, Some(error));
    }

    if facts.saw_output {
        let error = reason.unwrap_or_else(|| "agent exited mid-turn".to_owned());

        return TurnEnd::new(TurnEndStatus::Failed, Some(error));
    }

    let error = reason.unwrap_or_else(|| "agent exited without output".to_owned());

    TurnEnd::new(TurnEndStatus::Unknown, Some(error))
}

pub fn native_end(native: Native, interrupted: bool) -> TurnEnd {
    if interrupted {
        return TurnEnd::new(TurnEndStatus::Interrupted, None);
    }

    match native {
        Native::Succeeded => TurnEnd::new(TurnEndStatus::Completed, None),
        Native::Interrupted => aborted("interrupted outside Markhor".to_owned()),
        Native::Failed(failure) if failure.reason == Some(EndReason::Aborted) => {
            aborted(failure.message())
        }
        Native::Failed(failure) => TurnEnd {
            reason: failure.reason,
            ..TurnEnd::new(TurnEndStatus::Failed, Some(failure.message()))
        },
        Native::GaveUp(failure) => TurnEnd {
            reason: failure.reason,
            ..TurnEnd::new(TurnEndStatus::Failed, failure.text)
        },
    }
}

fn aborted(error: String) -> TurnEnd {
    TurnEnd {
        reason: Some(EndReason::Aborted),
        ..TurnEnd::new(TurnEndStatus::Interrupted, Some(error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::failure::Failure;

    fn facts(prompt_accepted: bool, saw_output: bool, interrupted: bool) -> TurnFacts {
        TurnFacts {
            prompt_accepted,
            saw_output,
            interrupted,
        }
    }

    #[test]
    fn unaccepted_prompt_fails() {
        let end = end_without_result(facts(false, true, false), None);

        assert_eq!(end.status, TurnEndStatus::Failed);
        assert_eq!(end.error.as_deref(), Some("prompt never reached the agent"));
    }

    #[test]
    fn seen_output_fails_mid_turn_and_silence_is_unknown() {
        let started = end_without_result(facts(true, true, false), None);
        let silent = end_without_result(facts(true, false, false), Some("no output".into()));

        assert_eq!(started.status, TurnEndStatus::Failed);
        assert_eq!(started.error.as_deref(), Some("agent exited mid-turn"));
        assert_eq!(silent.status, TurnEndStatus::Unknown);
        assert_eq!(silent.error.as_deref(), Some("no output"));
    }

    #[test]
    fn interrupt_wins_over_every_native_outcome() {
        assert_eq!(
            end_without_result(facts(true, true, true), None).status,
            TurnEndStatus::Interrupted
        );
        assert_eq!(
            native_end(Native::Succeeded, true).status,
            TurnEndStatus::Interrupted
        );
        assert_eq!(
            native_end(Native::Failed(Failure::of(&serde_json::Value::Null)), false),
            TurnEnd::new(
                TurnEndStatus::Failed,
                Some("OpenCode reported a failed execution".into())
            )
        );
    }
}
