use markhor_contract::adapter::AdapterEvent;
use serde_json::Value;

use crate::bus::{Kind, Native};
use crate::failure::Failure;
use crate::normalize::{Normalizer, Step};
use crate::payload::{content_text, error_text, tokens};
use crate::steer_inbox::Steering;
use crate::wire::tool_id;

impl Normalizer {
    /* oldest first; anchor: our prompt or compaction */
    pub fn reconcile(&mut self, messages: &[Value], anchor: &str, steering: &mut Steering) -> Step {
        let mine = |message: &&Value| {
            matches!(
                message.get("type").and_then(Value::as_str),
                Some("user" | "compaction")
            ) && message.get("id").and_then(Value::as_str) == Some(anchor)
        };

        let Some(start) = messages.iter().position(|message| mine(&message)) else {
            return Step::default();
        };

        let mut step = Step::relevant(Vec::new());

        let anchored = &messages[start];

        if anchored.get("type").and_then(Value::as_str) == Some("compaction")
            && anchored.get("status").and_then(Value::as_str) == Some("completed")
        {
            step.events.extend(self.compaction_seen());
        }

        for (index, message) in messages.iter().enumerate().skip(start + 1) {
            match message.get("type").and_then(Value::as_str) {
                Some("assistant") => {
                    self.started = true;
                    step.events.extend(self.assistant(message));
                }
                Some("idle") => {
                    step.end = Some(idle_outcome(message));

                    let next_user = messages[index + 1..].iter().find(|message| {
                        message.get("type").and_then(Value::as_str) == Some("user")
                    });

                    if !next_user.is_some_and(|user| steering.is_known(message_id(user))) {
                        break;
                    }
                }
                Some("user") if steering.is_known(message_id(message)) => {
                    if let Some(command_id) = steering.delivered(message_id(message)) {
                        step.events
                            .push(AdapterEvent::SteerDelivered { command_id });
                    }

                    step.end = None;
                }
                Some("user") => break,
                _ => {}
            }
        }

        step
    }

    fn assistant(&mut self, message: &Value) -> Vec<AdapterEvent> {
        let id = message
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let items = message.get("content").and_then(Value::as_array);

        let mut text = String::new();
        let mut reasoning = String::new();
        let mut tools = Vec::new();

        for item in items.into_iter().flatten() {
            let body = item.get("text").and_then(Value::as_str).unwrap_or_default();

            match item.get("type").and_then(Value::as_str) {
                Some("text") => text.push_str(body),
                Some("reasoning") => reasoning.push_str(body),
                Some("tool") => tools.extend(self.tool(id, item)),
                _ => {}
            }
        }

        let completed = message.pointer("/time/completed").is_some();

        if let Some(tokens) = message
            .get("tokens")
            .and_then(|counts| tokens(counts, message.get("cost")))
            .filter(|_| completed)
        {
            self.usage.insert(id.to_owned(), tokens);
        }

        let mut events: Vec<AdapterEvent> = Vec::new();

        events.extend(self.catch_up(id, Kind::Reasoning, &reasoning));
        events.extend(self.catch_up(id, Kind::Text, &text));
        events.extend(tools);

        events
    }

    fn tool(&mut self, message: &str, item: &Value) -> Vec<AdapterEvent> {
        let call = item.get("id").and_then(Value::as_str).unwrap_or_default();
        let name = item.get("name").and_then(Value::as_str).map(str::to_owned);
        let state = item.get("state").unwrap_or(&Value::Null);
        let tool = tool_id(message, call);

        let status = state
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("streaming");

        if status == "streaming" {
            return Vec::new();
        }

        let input = state
            .get("input")
            .cloned()
            .unwrap_or(Value::Null)
            .to_string();
        let mut events: Vec<AdapterEvent> =
            self.call(tool.clone(), name, input).into_iter().collect();

        let result = match status {
            "completed" => Some((
                false,
                content_text(state.get("content").unwrap_or(&Value::Null)),
            )),
            "error" => Some((
                true,
                error_text(state.get("error").unwrap_or(&Value::Null)).unwrap_or_default(),
            )),
            _ => None,
        };

        if let Some((is_error, output)) = result {
            events.extend(self.result(tool, is_error, output));
        }

        events
    }
}

fn message_id(message: &Value) -> &str {
    message
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn idle_outcome(message: &Value) -> Native {
    let error = || Failure::of(message.get("error").unwrap_or(&Value::Null));

    match message.get("outcome").and_then(Value::as_str) {
        Some("succeeded") => Native::Succeeded,
        Some("interrupted") => Native::Interrupted,
        Some("failed") => Native::Failed(error()),
        other => Native::Failed(Failure::text(format!("unknown idle outcome {other:?}"))),
    }
}
