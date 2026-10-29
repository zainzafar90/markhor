use std::collections::VecDeque;

use serde_json::Value;

use crate::acp_wire::Incoming;

/* the newest mode an update announced, and messages read ahead of their turn */
#[derive(Default)]
pub struct Watch {
    pub session: Option<String>,
    seen_mode: Option<String>,
    ahead: VecDeque<Incoming>,
}

impl Watch {
    /* true when it was a mode update: that one is consumed here */
    pub fn note(&mut self, method: &str, params: &Value) -> bool {
        if self
            .session
            .as_deref()
            .is_some_and(|session| params.get("sessionId").and_then(Value::as_str) != Some(session))
        {
            return false;
        }

        let update = params.get("update").unwrap_or(&Value::Null);
        let kind = update.get("sessionUpdate").and_then(Value::as_str);

        if let ("session/update", Some("current_mode_update")) = (method, kind) {
            self.seen_mode = update
                .get("currentModeId")
                .and_then(Value::as_str)
                .map(str::to_owned);

            return true;
        }

        false
    }

    pub fn read_ahead(&mut self, message: Incoming) {
        if let Incoming::Notification { method, params } = &message
            && self.note(method, params)
        {
            return;
        }

        self.ahead.push_back(message);
    }

    pub fn next_ahead(&mut self) -> Option<Incoming> {
        self.ahead.pop_front()
    }

    pub fn forget_mode(&mut self) {
        self.seen_mode = None;
    }

    pub fn take_mode(&mut self) -> Option<String> {
        self.seen_mode.take()
    }
}

#[cfg(test)]
#[path = "acp-watch-tests.rs"]
mod tests;
