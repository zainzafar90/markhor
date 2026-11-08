use std::process::ExitStatus;
use std::time::Duration;

use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::EndReason;
use markhor_contract::stderr_tail::{StderrTail, exit_text};
use tokio::sync::mpsc;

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

    pub fn into_event(self) -> AdapterEvent {
        AdapterEvent::Ended {
            status: self.status,
            error: self.error,
        }
    }

    /* the class goes just before its end */
    pub fn into_events(self) -> Vec<AdapterEvent> {
        let reason = self.reason.map(AdapterEvent::EndReason);

        reason.into_iter().chain([self.into_event()]).collect()
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TurnFacts {
    pub turn_sent: bool,
    pub saw_turn_output: bool,
    pub interrupted: bool,
}

pub fn turn_end(status: &str, error: &str, interrupted: bool) -> TurnEnd {
    if interrupted || status == "interrupted" {
        return TurnEnd::new(TurnEndStatus::Interrupted, None);
    }

    match status {
        "completed" if error.is_empty() => TurnEnd::new(TurnEndStatus::Completed, None),
        "failed" if error.is_empty() => TurnEnd::failed("Codex could not finish this turn."),
        _ if !error.is_empty() => TurnEnd::failed(error),
        other => TurnEnd::new(
            TurnEndStatus::Unknown,
            Some(format!("codex turn ended with status {other:?}")),
        ),
    }
}

/* exit rules fixed by the runtime doc */
pub fn end_without_result(facts: TurnFacts, timeout: Option<String>) -> TurnEnd {
    if facts.interrupted {
        return TurnEnd::new(TurnEndStatus::Interrupted, None);
    }

    if !facts.turn_sent {
        return TurnEnd::failed(timeout.unwrap_or_else(|| "turn never reached the agent".into()));
    }

    if facts.saw_turn_output {
        return TurnEnd::failed(timeout.unwrap_or_else(|| "agent exited mid-turn".into()));
    }

    let error = timeout.unwrap_or_else(|| "agent exited without output".to_owned());

    TurnEnd::new(TurnEndStatus::Unknown, Some(error))
}

/* detached tools may hold stderr open */
const STDERR_SETTLE: Duration = Duration::from_millis(500);

/* a crash says how it exited and why */
pub async fn explained(mut end: TurnEnd, exited: Option<ExitStatus>, tail: &StderrTail) -> TurnEnd {
    let Some(error) = end.error.take() else {
        return end;
    };

    tail.settled(STDERR_SETTLE).await;

    let error = match exited.filter(|status| !status.success()) {
        Some(status) => format!("{error} ({})", exit_text(Some(status))),
        None => error,
    };

    end.error = Some(tail.explain(&error));

    end
}

pub async fn send_end(events: &mpsc::Sender<AdapterEvent>, end: Option<TurnEnd>) {
    let Some(end) = end else {
        return;
    };

    for event in end.into_events() {
        if events.send(event).await.is_err() {
            tracing::debug!("turn ended after its receiver closed");

            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(turn_sent: bool, saw_turn_output: bool, interrupted: bool) -> TurnFacts {
        TurnFacts {
            turn_sent,
            saw_turn_output,
            interrupted,
        }
    }

    #[test]
    fn unsent_turn_fails() {
        let end = end_without_result(facts(false, false, false), None);

        assert_eq!(end.status, TurnEndStatus::Failed);
        assert_eq!(end.error.as_deref(), Some("turn never reached the agent"));
    }

    #[test]
    fn seen_output_fails_mid_turn() {
        let end = end_without_result(facts(true, true, false), None);

        assert_eq!(end.status, TurnEndStatus::Failed);
        assert_eq!(end.error.as_deref(), Some("agent exited mid-turn"));
    }

    #[test]
    fn silent_exit_after_turn_start_is_unknown() {
        let end = end_without_result(facts(true, false, false), None);

        assert_eq!(end.status, TurnEndStatus::Unknown);
    }

    #[test]
    fn timeouts_keep_the_status_rule_and_their_reason() {
        let unsent = end_without_result(facts(false, false, false), Some("slow".into()));
        let silent = end_without_result(facts(true, false, false), Some("slow".into()));
        let started = end_without_result(facts(true, true, false), Some("slow".into()));

        assert_eq!(unsent.status, TurnEndStatus::Failed);
        assert_eq!(silent.status, TurnEndStatus::Unknown);
        assert_eq!(started.status, TurnEndStatus::Failed);
        assert_eq!(started.error.as_deref(), Some("slow"));
    }

    #[test]
    fn interrupt_wins() {
        let end = end_without_result(facts(true, true, true), None);

        assert_eq!(end.status, TurnEndStatus::Interrupted);
        assert_eq!(turn_end("completed", "", true).status, end.status);
    }

    #[test]
    fn turn_status_maps_to_the_end() {
        let status = |status: &str, error: &str| turn_end(status, error, false);

        assert_eq!(status("completed", "").status, TurnEndStatus::Completed);
        assert_eq!(status("interrupted", "").status, TurnEndStatus::Interrupted);
        assert_eq!(status("failed", "boom"), TurnEnd::failed("boom"));
        assert_eq!(status("failed", "").status, TurnEndStatus::Failed);
        assert_eq!(status("inProgress", "").status, TurnEndStatus::Unknown);
    }
}
