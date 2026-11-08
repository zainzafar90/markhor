use markhor_contract::agent_input_limits::check_held;

use crate::wire::{Message, error_reply_line, parse_message};

const OVERLOADED: &str = "Markhor is holding too many requests for this agent.";

/* Some: the refusal for a request the hold has no room for */
pub fn refuse_overflow(held: &[String], line: &str) -> Option<String> {
    let Ok(Some(Message::ServerRequest { id, .. })) = parse_message(line) else {
        return None;
    };

    match check_held(held, line) {
        Ok(()) => None,
        Err(overload) => {
            tracing::warn!(%overload, "parked codex request refused; hold is full");

            Some(error_reply_line(&id, -32000, OVERLOADED))
        }
    }
}

#[cfg(test)]
#[path = "parked-held-tests.rs"]
mod tests;
