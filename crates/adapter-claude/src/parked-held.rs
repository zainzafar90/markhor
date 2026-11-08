use markhor_contract::adapter::{AdapterError, TurnRequest};
use markhor_contract::agent_input_limits::check_held;
use markhor_contract::warm::Parking;

use crate::agent_process::Carry;
use crate::control::deny_line;
use crate::parked_agent::ParkedClaude;
use crate::wire::{Frame, parse_frame};

const OVERLOADED: &str = "Markhor is holding too many requests for this agent.";

const BUSY_CREDENTIALED: &str =
    "Background work is still running. Send your message once it finishes.";

/* a stale run token cannot be reused, nor its work killed */
pub fn refuse_busy_credentialed(
    parking: &Parking<ParkedClaude>,
    request: &TurnRequest,
) -> Result<(), AdapterError> {
    let busy = parking
        .inspect(request.conversation_id, |parked| {
            parked.credentialed() && parked.activity().busy
        })
        .unwrap_or(false);

    match busy {
        true => Err(AdapterError::Unsupported(BUSY_CREDENTIALED.to_owned())),
        false => Ok(()),
    }
}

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
