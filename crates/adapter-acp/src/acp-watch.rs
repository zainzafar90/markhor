use std::collections::VecDeque;

use serde_json::Value;

use crate::acp_config_update::config_current;
use crate::acp_wire::Incoming;

/* preserve latest mode and messages read ahead */
#[derive(Default)]
pub struct Watch {
    pub session: Option<String>,
    seen_mode: Option<String>,
    seen_model: Option<String>,
    ahead: VecDeque<Incoming>,
}

impl Watch {
    /* consume mode updates before turn processing */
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

        if let ("session/update", Some("config_option_update")) = (method, kind) {
            let seen = |category| config_current(update, category).map(str::to_owned);
            let (mode, model) = (seen("mode"), seen("model"));
            let used = mode.is_some() || model.is_some();

            self.seen_mode = mode.or(self.seen_mode.take());
            self.seen_model = model.or(self.seen_model.take());

            return used;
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

    pub fn has_ahead(&self) -> bool {
        !self.ahead.is_empty()
    }

    pub fn next_ahead(&mut self) -> Option<Incoming> {
        self.ahead.pop_front()
    }

    pub fn forget_mode(&mut self) {
        self.seen_mode = None;
    }

    pub fn note_model(&mut self, model: &str) {
        self.seen_model = Some(model.to_owned());
    }

    pub fn take_model(&mut self) -> Option<String> {
        self.seen_model.take()
    }

    pub fn take_mode(&mut self) -> Option<String> {
        self.seen_mode.take()
    }
}

#[cfg(test)]
#[path = "acp-watch-tests.rs"]
mod tests;
