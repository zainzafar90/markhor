use std::time::{SystemTime, UNIX_EPOCH};

use crate::agent_process::Carry;
use crate::wire::{ContentBlock, Frame};

const TOOL: &str = "ScheduleWakeup";

/* Claude jitters a wake early, never later */
const EARLY_FIRE_MS: u64 = 120_000;

const MAX_OPEN_CALLS: usize = 8;

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

/* the tool result is the only sign; a failed call clears */
pub fn track_wakeup(carry: &mut Carry, frame: &Frame, blocks: &[ContentBlock], now_ms: u64) {
    match frame {
        Frame::Assistant(_) => remember_calls(carry, blocks),
        Frame::User(message) if !carry.wakeup_calls.is_empty() => {
            let returned = blocks
                .iter()
                .filter(|block| block.kind == "tool_result")
                .filter(|block| take_call(carry, &block.tool_use_id))
                .count();

            if returned > 0 {
                carry.wakeup_due = message
                    .tool_use_result
                    .as_ref()
                    .and_then(|result| result.get("scheduledFor"))
                    .and_then(serde_json::Value::as_u64)
                    .filter(|due| *due > 0);
            }
        }
        Frame::System(system) if system.subtype == "init" => {
            /* a turn at or near the due time is the wake */
            if carry
                .wakeup_due
                .is_some_and(|due| now_ms + EARLY_FIRE_MS >= due)
            {
                carry.wakeup_due = None;
            }
        }
        _ => {}
    }
}

fn remember_calls(carry: &mut Carry, blocks: &[ContentBlock]) {
    for block in blocks {
        if block.kind == "tool_use"
            && block.name == TOOL
            && carry.wakeup_calls.len() < MAX_OPEN_CALLS
        {
            carry.wakeup_calls.push(block.id.clone());
        }
    }
}

fn take_call(carry: &mut Carry, id: &str) -> bool {
    let before = carry.wakeup_calls.len();

    carry.wakeup_calls.retain(|call| call != id);

    carry.wakeup_calls.len() != before
}

#[cfg(test)]
#[path = "parked-wakeup-tests.rs"]
mod tests;
