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

    /* pi's own error text, classified */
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

    /* pi may still run: pause the queue */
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
    pub prompt_sent: bool,
    pub saw_turn_output: bool,
    pub interrupted: bool,
}

/* what the settled run itself reported */
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunStop {
    pub aborted: bool,
    pub error: Option<String>,
}

pub fn settled_end(stop: &RunStop, interrupted: bool) -> TurnEnd {
    if interrupted {
        return TurnEnd::new(TurnEndStatus::Interrupted, None);
    }

    if stop.aborted {
        return TurnEnd {
            reason: Some(EndReason::Aborted),
            ..TurnEnd::new(
                TurnEndStatus::Interrupted,
                Some("pi aborted the turn".into()),
            )
        };
    }

    match &stop.error {
        Some(error) => TurnEnd::native_failure(error.clone()),
        None => TurnEnd::new(TurnEndStatus::Completed, None),
    }
}

/* same exit rules as the other adapters */
pub fn end_without_result(facts: TurnFacts, timeout: Option<String>) -> TurnEnd {
    if facts.interrupted {
        return TurnEnd::new(TurnEndStatus::Interrupted, None);
    }

    if !facts.prompt_sent {
        return TurnEnd::failed(timeout.unwrap_or_else(|| "turn never reached the agent".into()));
    }

    if facts.saw_turn_output {
        return TurnEnd::failed(timeout.unwrap_or_else(|| "agent exited mid-turn".into()));
    }

    let error = timeout.unwrap_or_else(|| "agent exited without output".to_owned());

    TurnEnd::new(TurnEndStatus::Unknown, Some(error))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(prompt_sent: bool, saw_turn_output: bool, interrupted: bool) -> TurnFacts {
        TurnFacts {
            prompt_sent,
            saw_turn_output,
            interrupted,
        }
    }

    #[test]
    fn exits_without_a_settled_run_follow_the_shared_rules() {
        let unsent = end_without_result(facts(false, false, false), None);
        let silent = end_without_result(facts(true, false, false), None);
        let started = end_without_result(facts(true, true, false), Some("slow".into()));

        assert_eq!(unsent, TurnEnd::failed("turn never reached the agent"));
        assert_eq!(silent.status, TurnEndStatus::Unknown);
        assert_eq!(started, TurnEnd::failed("slow"));
        assert_eq!(
            end_without_result(facts(true, true, true), None).status,
            TurnEndStatus::Interrupted
        );
    }

    #[test]
    fn an_unconfirmed_cleanup_is_unknown_so_the_queue_pauses() {
        let done = TurnEnd::new(TurnEndStatus::Completed, None);
        let stopped = TurnEnd::new(TurnEndStatus::Interrupted, None);
        let unsure = || Cleanup::Unknown("pi did not exit".into());

        assert_eq!(
            done.clone().after(unsure()),
            TurnEnd::new(TurnEndStatus::Unknown, Some("pi did not exit".into()))
        );
        assert_eq!(stopped.after(unsure()).status, TurnEndStatus::Unknown);
        assert_eq!(done.after(Cleanup::Reaped).status, TurnEndStatus::Completed);
    }

    #[test]
    fn a_settled_run_ends_by_its_last_message() {
        let error = RunStop {
            aborted: false,
            error: Some("overloaded".into()),
        };
        let aborted = RunStop {
            aborted: true,
            error: None,
        };

        assert_eq!(
            settled_end(&RunStop::default(), false).status,
            TurnEndStatus::Completed
        );
        assert_eq!(
            settled_end(&error, false).reason,
            Some(EndReason::Overloaded)
        );
        assert_eq!(
            settled_end(&aborted, false).reason,
            Some(EndReason::Aborted),
            "pi stopped on its own, not the user"
        );
        assert_eq!(settled_end(&error, true).status, TurnEndStatus::Interrupted);
    }
}
