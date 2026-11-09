use std::time::{SystemTime, UNIX_EPOCH};

use markhor_contract::adapter::AdapterEvent;
use serde_json::Value;

use crate::drive::Driver;
use crate::history_read::created;

/* OpenCode and Markhor clocks may differ */
const CLOCK_SLACK_MS: f64 = 5_000.0;

pub fn now_millis() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed| elapsed.as_millis() as f64)
}

/* first user message since dispatch, not a steer */
fn command_message(messages: &[Value], since: f64, known: impl Fn(&str) -> bool) -> Option<&str> {
    messages
        .iter()
        .filter(|message| message.get("type").and_then(Value::as_str) == Some("user"))
        .filter(|message| created(message).is_some_and(|at| at >= since - CLOCK_SLACK_MS))
        .filter_map(|message| message.get("id").and_then(Value::as_str))
        .find(|id| !known(id))
}

impl Driver {
    /* a drop before delivery lost the id */
    pub(crate) fn adopt_command_turn(&mut self, messages: &[Value]) -> Option<AdapterEvent> {
        if !self.command_ref_due {
            return None;
        }

        let steering = &self.steering;
        let id =
            command_message(messages, self.command_since, |id| steering.is_known(id))?.to_owned();

        self.command_ref_due = false;
        self.anchor = Some(id.clone());

        Some(AdapterEvent::NativeTurn { turn_ref: id })
    }
}
