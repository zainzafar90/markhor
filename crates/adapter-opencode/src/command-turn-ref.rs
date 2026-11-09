use std::collections::HashSet;

use markhor_contract::adapter::AdapterEvent;
use serde_json::Value;

use crate::drive::Driver;
use crate::session_api::SessionApi;

fn ids(messages: &[Value]) -> HashSet<String> {
    messages
        .iter()
        .filter_map(|message| message.get("id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

/* first new user message, not a steer */
fn command_message<'a>(
    messages: &'a [Value],
    before: &HashSet<String>,
    known: impl Fn(&str) -> bool,
) -> Option<&'a str> {
    messages
        .iter()
        .filter(|message| message.get("type").and_then(Value::as_str) == Some("user"))
        .filter_map(|message| message.get("id").and_then(Value::as_str))
        .find(|id| !before.contains(*id) && !known(id))
}

/* read before dispatch; unknown means never adopt */
pub(crate) async fn command_floor(api: &SessionApi, command: bool) -> Option<HashSet<String>> {
    if !command {
        return None;
    }

    match api.messages().await {
        Ok(messages) => Some(ids(&messages)),
        Err(reason) => {
            tracing::warn!(%reason, "no message boundary before command");

            None
        }
    }
}

impl Driver {
    /* a drop before delivery lost the id */
    pub(crate) fn adopt_command_turn(&mut self, messages: &[Value]) -> Option<AdapterEvent> {
        if !self.command_ref_due {
            return None;
        }

        let before = self.command_before.as_ref()?;
        let steering = &self.steering;
        let id = command_message(messages, before, |id| steering.is_known(id))?.to_owned();

        self.command_ref_due = false;
        self.anchor = Some(id.clone());

        Some(AdapterEvent::NativeTurn { turn_ref: id })
    }
}
