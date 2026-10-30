use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::EndReason;

use crate::failure_class::classify;
use crate::group::Cleanup;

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

    pub fn failed(error: impl Into<String>) -> Self {
        Self::new(TurnEndStatus::Failed, Some(error.into()))
    }

    /* the CLI's own error text, classified */
    pub fn native_failure(error: impl Into<String>) -> Self {
        let error = error.into();

        Self {
            reason: classify(&error),
            ..Self::failed(error)
        }
    }

    pub fn reason_event(&self) -> Option<AdapterEvent> {
        self.reason.map(AdapterEvent::EndReason)
    }

    /* the agent may still run: pause the queue */
    pub fn after(mut self, cleanup: Cleanup) -> Self {
        let Cleanup::Unknown(reason) = cleanup else {
            return self;
        };

        self.status = TurnEndStatus::Unknown;
        self.error = Some(match self.error {
            Some(error) => format!("{error}; {reason}"),
            None => reason,
        });

        self
    }

    pub fn into_event(self) -> AdapterEvent {
        AdapterEvent::Ended {
            status: self.status,
            error: self.error,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TurnFacts {
    pub saw_turn_output: bool,
    pub interrupted: bool,
}

/* the final frame: success, or the CLI's error text */
pub fn result_end(is_error: bool, text: &str, interrupted: bool) -> TurnEnd {
    if interrupted {
        return TurnEnd::new(TurnEndStatus::Interrupted, None);
    }

    match (is_error, text) {
        (false, _) => TurnEnd::new(TurnEndStatus::Completed, None),
        (true, "") => TurnEnd::failed("cursor-agent could not finish this turn"),
        (true, text) => TurnEnd::native_failure(text),
    }
}

/* no result: it may have acted, so never a plain failure */
pub fn end_without_result(facts: TurnFacts, timeout: Option<String>) -> TurnEnd {
    if facts.interrupted {
        return TurnEnd::new(TurnEndStatus::Interrupted, None);
    }

    let exit = match facts.saw_turn_output {
        true => "agent exited mid-turn",
        false => "agent exited without output",
    };

    TurnEnd::new(
        TurnEndStatus::Unknown,
        Some(timeout.unwrap_or_else(|| exit.to_owned())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(saw_turn_output: bool, interrupted: bool) -> TurnFacts {
        TurnFacts {
            saw_turn_output,
            interrupted,
        }
    }

    #[test]
    fn an_exit_without_a_result_is_unknown_even_after_output() {
        let silent = end_without_result(facts(false, false), None);
        let started = end_without_result(facts(true, false), Some("slow".into()));
        let crashed = end_without_result(facts(true, false), None);

        assert_eq!(silent.status, TurnEndStatus::Unknown);
        assert_eq!(
            started,
            TurnEnd::new(TurnEndStatus::Unknown, Some("slow".into()))
        );
        assert_eq!(crashed.status, TurnEndStatus::Unknown);
        assert_eq!(
            end_without_result(facts(true, true), None).status,
            TurnEndStatus::Interrupted
        );
    }

    #[test]
    fn an_unconfirmed_cleanup_is_unknown_so_the_queue_pauses() {
        let done = TurnEnd::new(TurnEndStatus::Completed, None);
        let unsure = || Cleanup::Unknown("cursor-agent did not exit".into());

        assert_eq!(done.clone().after(unsure()).status, TurnEndStatus::Unknown);
        assert_eq!(done.after(Cleanup::Reaped).status, TurnEndStatus::Completed);
    }

    #[test]
    fn a_final_frame_ends_by_its_flag_and_a_stop_wins() {
        let signed_out = result_end(true, "Authentication required", false);

        assert_eq!(
            result_end(false, "hi", false).status,
            TurnEndStatus::Completed
        );
        assert_eq!(signed_out.reason, Some(EndReason::SignedOut));
        assert_eq!(result_end(true, "", false).status, TurnEndStatus::Failed);
        assert_eq!(
            result_end(true, "boom", true).status,
            TurnEndStatus::Interrupted
        );
    }
}
