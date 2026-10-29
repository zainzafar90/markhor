use crate::ffi::ffi_records_composer::{SendMode, SteerAvailability};

pub const COMPACT: &str = "/compact";
pub const CANNOT_STEER: &str = "This agent cannot steer mid-turn, so Send queues the message.";

pub struct SteerInput<'a> {
    pub run_id: Option<&'a str>,
    pub turn_text: Option<&'a str>,
    pub can_steer: bool,
    pub stopping: bool,
    pub offline: bool,
    pub staged: u32,
    pub text: &'a str,
}

fn hidden(reason: Option<&str>) -> SteerAvailability {
    SteerAvailability::Hidden {
        reason: reason.map(str::to_owned),
    }
}

fn off(reason: &str) -> SteerAvailability {
    SteerAvailability::Off {
        reason: reason.to_owned(),
    }
}

/* only a live, capable run gets a button */
pub fn steer_gate(input: &SteerInput) -> SteerAvailability {
    let Some(run_id) = input.run_id else {
        return hidden(None);
    };
    let typed = input.text.trim();

    if input.stopping {
        return hidden(Some("Stopping: this turn takes no more input."));
    }

    if !input.can_steer {
        return hidden(Some(CANNOT_STEER));
    }

    let Some(turn) = input.turn_text else {
        return off("Loading this turn: steer once it is known.");
    };

    if turn.trim() == COMPACT {
        return off("Compacting: steer once it finishes.");
    }

    if input.offline {
        return off("Offline: a steer is never queued. Your text stays here.");
    }

    if input.staged > 0 {
        return off("Steer sends text only. Remove the attachments to steer.");
    }

    if typed == COMPACT {
        return off("/compact needs its own turn. Send it as a message.");
    }

    if typed.is_empty() {
        return off("Type what the agent should change.");
    }

    SteerAvailability::Ready {
        run_id: run_id.to_owned(),
    }
}

/* a pending approval or question makes Send steer */
pub fn default_mode(setting: SendMode, awaiting_user: bool) -> SendMode {
    if awaiting_user {
        SendMode::Steer
    } else {
        setting
    }
}

pub enum SendChoice {
    Queue,
    Steer,
    Blocked(String),
}

pub fn choose_send(gate: &SteerAvailability, mode: SendMode) -> SendChoice {
    if mode == SendMode::Queue {
        return SendChoice::Queue;
    }

    match gate {
        SteerAvailability::Hidden { reason } => SendChoice::Blocked(
            reason
                .clone()
                .unwrap_or_else(|| "Nothing is running to steer.".to_owned()),
        ),
        SteerAvailability::Off { reason } => SendChoice::Blocked(reason.clone()),
        SteerAvailability::Ready { .. } => SendChoice::Steer,
    }
}

#[cfg(test)]
#[path = "chat-steer-tests.rs"]
mod tests;
