use std::collections::{HashMap, HashSet};

use serde_json::Value;
use zenro_contract::adapter::AdapterEvent;

use crate::ending::RunStop;
use crate::usage::UsageTrack;
use crate::wire::text_at;

/* streamed text per content block, current message */
#[derive(Debug, Default)]
pub struct Normalizer {
    text: HashMap<u64, String>,
    thinking: HashMap<u64, String>,
    called: HashSet<String>,
    running: HashSet<String>,
    pub stop: RunStop,
    pub usage: UsageTrack,
}

impl Normalizer {
    pub fn tools_running(&self) -> bool {
        !self.running.is_empty()
    }

    pub fn event(&mut self, kind: &str, body: &Value) -> Vec<AdapterEvent> {
        let assistant = text_at(body, "/message/role") == "assistant";

        match kind {
            "message_start" if assistant => {
                self.text.clear();
                self.thinking.clear();

                Vec::new()
            }
            "message_update" => self.update(&body["assistantMessageEvent"]),
            "message_end" if assistant => self.finished(&body["message"]),
            /* nested model work; turn_end repeats it */
            "message_end" if text_at(body, "/message/role") == "toolResult" => {
                if let Some(usage) = body.pointer("/message/usage") {
                    self.usage.unattributed(Some(usage));
                }

                Vec::new()
            }
            "entry_appended" if text_at(body, "/entry/type") == "usage" => {
                self.usage.message(&body["entry"]);

                Vec::new()
            }
            "tool_execution_start" => {
                self.running.insert(text_at(body, "/toolCallId").to_owned());
                self.tool_started(body)
            }
            "tool_execution_end" => {
                self.running.remove(text_at(body, "/toolCallId"));
                self.tool_ended(body)
            }
            "compaction_end" => {
                if let Some(result) = body.get("result").filter(|result| result.is_object()) {
                    self.usage.unattributed(result.get("usage"));
                }

                Vec::new()
            }
            "auto_retry_end" if body["success"] == false => {
                self.stop.error = Some(text_at(body, "/finalError").to_owned())
                    .filter(|error| !error.is_empty())
                    .or_else(|| Some("pi gave up retrying".to_owned()));

                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    fn update(&mut self, update: &Value) -> Vec<AdapterEvent> {
        let index = update["contentIndex"].as_u64().unwrap_or(0);
        let delta = text_at(update, "/delta");

        if delta.is_empty() {
            return Vec::new();
        }

        match text_at(update, "/type") {
            "text_delta" => {
                self.text.entry(index).or_default().push_str(delta);

                vec![AdapterEvent::TextDelta(delta.to_owned())]
            }
            "thinking_delta" => {
                self.thinking.entry(index).or_default().push_str(delta);

                vec![AdapterEvent::ReasoningDelta(delta.to_owned())]
            }
            _ => Vec::new(),
        }
    }

    /* the final message is authoritative; send what streaming missed */
    fn finished(&mut self, message: &Value) -> Vec<AdapterEvent> {
        self.stop = match text_at(message, "/stopReason") {
            "error" => RunStop {
                aborted: false,
                error: Some(text_at(message, "/errorMessage").to_owned())
                    .filter(|error| !error.is_empty())
                    .or_else(|| Some("pi could not finish this turn".to_owned())),
            },
            "aborted" => RunStop {
                aborted: true,
                error: None,
            },
            _ => RunStop::default(),
        };

        self.usage.message(message);

        let blocks = message["content"].as_array().map_or(&[][..], Vec::as_slice);
        let mut events = Vec::new();

        for (index, block) in (0u64..).zip(blocks) {
            let (streamed, full, reasoning) = match text_at(block, "/type") {
                "text" => (&mut self.text, text_at(block, "/text"), false),
                "thinking" => (&mut self.thinking, text_at(block, "/thinking"), true),
                _ => continue,
            };

            let seen = streamed.entry(index).or_default();

            if let Some(rest) = full
                .strip_prefix(seen.as_str())
                .filter(|rest| !rest.is_empty())
            {
                events.push(match reasoning {
                    true => AdapterEvent::ReasoningDelta(rest.to_owned()),
                    false => AdapterEvent::TextDelta(rest.to_owned()),
                });
            }

            *seen = full.to_owned();
        }

        events
    }

    fn tool_started(&mut self, body: &Value) -> Vec<AdapterEvent> {
        let id = text_at(body, "/toolCallId");

        if id.is_empty() || !self.called.insert(id.to_owned()) {
            return Vec::new();
        }

        vec![AdapterEvent::ToolCall {
            tool_id: id.to_owned(),
            name: text_at(body, "/toolName").to_owned(),
            input: body.get("args").unwrap_or(&Value::Null).to_string(),
        }]
    }

    fn tool_ended(&mut self, body: &Value) -> Vec<AdapterEvent> {
        if text_at(body, "/toolCallId").is_empty() {
            return Vec::new();
        }

        let mut events = self.tool_started(body);
        let output: Vec<&str> = body
            .pointer("/result/content")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|block| block.get("text").and_then(Value::as_str))
            .collect();

        events.push(AdapterEvent::ToolResult {
            tool_id: text_at(body, "/toolCallId").to_owned(),
            is_error: body["isError"] == true,
            output: output.join("\n"),
        });

        events
    }
}
