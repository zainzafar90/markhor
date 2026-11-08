use markhor_contract::agent_input_limits::check_held;

use crate::agent_process::Carry;
use crate::control::deny_line;
use crate::wire::{Frame, parse_frame};

const OVERLOADED: &str = "Markhor is holding too many requests for this agent.";

/* Some: the denial for an ask the hold has no room for */
pub fn refuse_overflow(carry: &Carry, line: &str) -> Option<String> {
    let Ok(Frame::ControlRequest(control)) = parse_frame(line) else {
        return None;
    };

    match check_held(&carry.held, line) {
        Ok(()) => None,
        Err(overload) => {
            tracing::warn!(%overload, "parked claude ask denied; hold is full");

            Some(deny_line(&control.request_id, OVERLOADED))
        }
    }
}

#[cfg(test)]
#[path = "parked-held-tests.rs"]
mod tests;
