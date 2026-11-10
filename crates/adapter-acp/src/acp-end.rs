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

    pub fn failed(error: impl Into<String>) -> Self {
        Self::new(TurnEndStatus::Failed, Some(error.into()))
    }

    /* the prompt may have run; never retried */
    pub fn unknown(error: impl Into<String>) -> Self {
        Self::new(TurnEndStatus::Unknown, Some(error.into()))
    }

    pub fn interrupted() -> Self {
        Self::new(TurnEndStatus::Interrupted, None)
    }

    pub fn signed_out(error: impl Into<String>) -> Self {
        Self {
            reason: Some(EndReason::SignedOut),
            ..Self::failed(error)
        }
    }

    /* the reason event goes first */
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

pub fn end_for_stop(stop_reason: &str) -> TurnEnd {
    match stop_reason {
        "end_turn" => TurnEnd::new(TurnEndStatus::Completed, None),
        "cancelled" => TurnEnd::interrupted(),
        "refusal" => TurnEnd::failed("The agent refused to continue (stop reason: refusal)."),
        "max_tokens" => TurnEnd::failed("The agent ran out of tokens (stop reason: max_tokens)."),
        "max_turn_requests" => {
            TurnEnd::failed("The agent hit its request limit (stop reason: max_turn_requests).")
        }
        other => TurnEnd::failed(format!(
            "The agent ended the turn with an unrecognised stop reason: {}",
            clipped_reason(other)
        )),
    }
}

/* the server masks a secret cut here */
fn clipped_reason(reason: &str) -> String {
    let mut chars = reason.chars();
    let mut text: String = chars.by_ref().take(60).collect();

    if chars.next().is_some() {
        text.push('…');
    }

    text
}

#[cfg(test)]
#[path = "acp-end-tests.rs"]
mod tests;
