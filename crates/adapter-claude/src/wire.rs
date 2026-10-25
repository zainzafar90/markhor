use serde::Deserialize;
use serde_json::Value;

use crate::context_window::CompactMetadata;
use crate::control::ControlRequest;
use crate::usage::{ModelMap, SubagentStats, UsageBody};
pub use crate::wire_control::{ControlResponseFrame, LifecycleFrame};

#[derive(Debug)]
pub enum Frame {
    System(SystemFrame),
    StreamEvent(StreamEventFrame),
    Assistant(MessageFrame),
    User(MessageFrame),
    Result(ResultFrame),
    ControlRequest(ControlRequest),
    ControlResponse(ControlResponseFrame),
    Lifecycle(LifecycleFrame),
    RateLimit(Value),
    Other(String),
}

#[derive(Debug, Default, Deserialize)]
pub struct SystemFrame {
    #[serde(default)]
    pub subtype: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub session_id: String,
    #[serde(default)]
    pub compact_metadata: Option<CompactMetadata>,
    /* background_tasks_changed: the live tasks */
    #[serde(default)]
    pub tasks: Option<Vec<Value>>,
}

#[derive(Debug, Default, Deserialize)]
pub struct StreamEventFrame {
    #[serde(default)]
    pub parent_tool_use_id: Option<String>,
    #[serde(default)]
    pub event: StreamEvent,
}

#[derive(Debug, Default, Deserialize)]
pub struct StreamEvent {
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub delta: Delta,
    #[serde(default)]
    pub message: MessageBody,
}

#[derive(Debug, Default, Deserialize)]
pub struct Delta {
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub thinking: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct MessageFrame {
    #[serde(default)]
    pub parent_tool_use_id: Option<String>,
    #[serde(default)]
    pub uuid: Option<String>,
    #[serde(default)]
    pub message: MessageBody,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct MessageBody {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub content: Value,
    #[serde(default)]
    pub usage: Option<UsageBody>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ContentBlock {
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub thinking: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub input: Value,
    #[serde(default)]
    pub tool_use_id: String,
    #[serde(default)]
    pub is_error: Option<bool>,
    #[serde(default)]
    pub content: Value,
}

impl MessageBody {
    pub fn blocks(&self) -> Vec<ContentBlock> {
        let Some(items) = self.content.as_array() else {
            return Vec::new();
        };

        items
            .iter()
            .filter_map(|item| ContentBlock::deserialize(item).ok())
            .collect()
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct ResultFrame {
    #[serde(default)]
    pub subtype: String,
    #[serde(default)]
    pub is_error: bool,
    #[serde(default)]
    pub result: Option<String>,
    #[serde(default)]
    pub errors: Vec<Value>,
    #[serde(default)]
    pub usage: UsageBody,
    #[serde(rename = "modelUsage", default)]
    pub model_usage: Option<ModelMap>,
    #[serde(default)]
    pub model_usage_since_last_result: Option<ModelMap>,
    #[serde(default)]
    pub subagent_stats: Option<SubagentStats>,
    #[serde(default)]
    pub terminal_reason: Option<String>,
}

pub fn parse_frame(line: &str) -> Result<Frame, serde_json::Error> {
    let value: Value = serde_json::from_str(line)?;

    let kind = value.get("type").and_then(Value::as_str).unwrap_or("");

    let frame = match kind {
        "system" => Frame::System(serde_json::from_value(value)?),
        "stream_event" => Frame::StreamEvent(serde_json::from_value(value)?),
        "assistant" => Frame::Assistant(serde_json::from_value(value)?),
        "user" => Frame::User(serde_json::from_value(value)?),
        "result" => Frame::Result(serde_json::from_value(value)?),
        "control_request" => Frame::ControlRequest(serde_json::from_value(value)?),
        "control_response" => Frame::ControlResponse(serde_json::from_value(value)?),
        "command_lifecycle" => Frame::Lifecycle(serde_json::from_value(value)?),
        "rate_limit_event" => Frame::RateLimit(value),
        other => Frame::Other(other.to_owned()),
    };

    Ok(frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_types_and_bad_json_are_distinct() {
        assert!(matches!(
            parse_frame(r#"{"type":"mystery"}"#),
            Ok(Frame::Other(kind)) if kind == "mystery"
        ));

        assert!(parse_frame("not json").is_err());
    }

    #[test]
    fn lifecycle_and_control_responses_parse_to_their_frames() {
        let lifecycle = r#"{"type":"command_lifecycle","command_uuid":"u1","state":"started"}"#;
        let reply = r#"{"type":"control_response","response":{"subtype":"error","request_id":"r","error":"no"}}"#;

        assert!(matches!(
            parse_frame(lifecycle),
            Ok(Frame::Lifecycle(frame)) if frame.command_uuid == "u1" && frame.state == "started"
        ));
        assert!(matches!(
            parse_frame(reply),
            Ok(Frame::ControlResponse(frame)) if frame.failure().as_deref() == Some("no")
        ));
    }
}
