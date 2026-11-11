use serde::Deserialize;
use serde_json::{Value, json};

use crate::null_default::null_default;

/* one stdin message's progress: queued, started, completed */
#[derive(Debug, Default, Deserialize)]
pub struct LifecycleFrame {
    #[serde(default, deserialize_with = "null_default")]
    pub command_uuid: String,
    #[serde(default, deserialize_with = "null_default")]
    pub state: String,
}

impl LifecycleFrame {
    /* a turn took it up or it ended */
    pub fn taken_up(&self) -> bool {
        matches!(
            self.state.as_str(),
            "started" | "completed" | "cancelled" | "canceled" | "failed"
        )
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct ControlResponseFrame {
    #[serde(default, deserialize_with = "null_default")]
    pub response: ControlResponseBody,
}

#[derive(Debug, Default, Deserialize)]
pub struct ControlResponseBody {
    #[serde(default, deserialize_with = "null_default")]
    pub subtype: String,
    #[serde(default, deserialize_with = "null_default")]
    pub request_id: String,
    #[serde(default)]
    pub error: Option<String>,
}

impl ControlResponseFrame {
    pub fn request_id(&self) -> &str {
        &self.response.request_id
    }

    pub fn failure(&self) -> Option<String> {
        match self.response.subtype.as_str() {
            "error" => Some(
                self.response
                    .error
                    .clone()
                    .unwrap_or_else(|| "no reason given".to_owned()),
            ),
            _ => None,
        }
    }
}

/* the uuid comes back in command_lifecycle */
pub fn user_message_line(content: Value, uuid: &str) -> String {
    json!({
        "type": "user",
        "uuid": uuid,
        "message": { "role": "user", "content": content },
        "parent_tool_use_id": null,
    })
    .to_string()
}

/* now aborts open tool calls; next waits */
pub fn steer_line(text: &str, uuid: &str, now: bool) -> String {
    let priority = match now {
        true => "now",
        false => "next",
    };

    json!({
        "type": "user",
        "uuid": uuid,
        "priority": priority,
        "message": { "role": "user", "content": text },
        "parent_tool_use_id": null,
    })
    .to_string()
}

pub fn interrupt_request_line(request_id: &str) -> String {
    control_line(request_id, json!({ "subtype": "interrupt" }))
}

/* Ctrl+B for one foreground task */
pub fn background_request_line(request_id: &str, tool_use_id: &str) -> String {
    control_line(
        request_id,
        json!({ "subtype": "background_tasks", "tool_use_id": tool_use_id }),
    )
}

/* stops one sub-agent; the turn goes on */
pub fn stop_task_request_line(request_id: &str, task_id: &str) -> String {
    control_line(
        request_id,
        json!({ "subtype": "stop_task", "task_id": task_id }),
    )
}

/* None: the user's default model */
pub fn set_model_line(request_id: &str, model: Option<&str>) -> String {
    control_line(
        request_id,
        json!({ "subtype": "set_model", "model": model }),
    )
}

pub fn effort_line(request_id: &str, effort: &str) -> String {
    let settings = json!({ "effortLevel": effort });

    control_line(
        request_id,
        json!({ "subtype": "apply_flag_settings", "settings": settings }),
    )
}

fn control_line(request_id: &str, request: Value) -> String {
    json!({
        "type": "control_request",
        "request_id": request_id,
        "request": request,
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(line: &str) -> Value {
        serde_json::from_str(line).unwrap()
    }

    #[test]
    fn user_line_matches_stream_json_shape_and_carries_its_uuid() {
        let line = parsed(&user_message_line("hi".into(), "u-1"));

        assert_eq!(line["type"], "user");
        assert_eq!(line["uuid"], "u-1");
        assert_eq!(line["message"]["role"], "user");
        assert_eq!(line["message"]["content"], "hi");
        assert!(line["parent_tool_use_id"].is_null());
    }

    #[test]
    fn steer_line_is_a_user_message_with_a_priority() {
        let now = parsed(&steer_line("tabs", "s-1", true));
        let next = parsed(&steer_line("tabs", "s-2", false));

        assert_eq!(now["type"], "user");
        assert_eq!(now["uuid"], "s-1");
        assert_eq!(now["priority"], "now");
        assert_eq!(now["message"]["content"], "tabs");
        assert!(now["parent_tool_use_id"].is_null());
        assert_eq!(next["priority"], "next");
    }

    #[test]
    fn live_settings_use_the_set_model_and_flag_settings_requests() {
        let model = parsed(&set_model_line("m", Some("sonnet")));
        let effort = parsed(&effort_line("e", "high"));

        assert_eq!(model["request"]["subtype"], "set_model");
        assert_eq!(model["request"]["model"], "sonnet");
        assert!(parsed(&set_model_line("m", None))["request"]["model"].is_null());
        assert_eq!(effort["request"]["subtype"], "apply_flag_settings");
        assert_eq!(effort["request"]["settings"]["effortLevel"], "high");
    }
}
