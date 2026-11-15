use markhor_contract::wire_repair::repair_surrogates;
use serde::Deserialize;
use serde_json::Value;

use crate::context_window::CompactMetadata;
use crate::control::ControlRequest;
use crate::null_default::null_default;
use crate::task_frame::TaskFields;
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
    /* still ends the turn, as Failed */
    UnreadableResult,
    Other(String),
}

#[derive(Debug, Default, Deserialize)]
pub struct SystemFrame {
    #[serde(default, deserialize_with = "null_default")]
    pub subtype: String,
    #[serde(default, deserialize_with = "null_default")]
    pub model: String,
    #[serde(default, deserialize_with = "null_default")]
    pub session_id: String,
    #[serde(default)]
    pub compact_metadata: Option<CompactMetadata>,
    /* background_tasks_changed: the live tasks */
    #[serde(default)]
    pub tasks: Option<Vec<Value>>,
    /* init: each server as the CLI listed it */
    #[serde(default, deserialize_with = "null_default")]
    pub mcp_servers: Vec<Value>,
    /* api_retry: which try, and how many are allowed */
    #[serde(default)]
    pub attempt: Option<u32>,
    #[serde(default)]
    pub max_retries: Option<u32>,
    #[serde(flatten)]
    pub task: TaskFields,
}

impl SystemFrame {
    pub fn is_api_retry(&self) -> bool {
        self.subtype == "api_retry"
    }

    pub fn is_compacting(&self) -> bool {
        self.subtype == "status" && self.task.status == "compacting"
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct StreamEventFrame {
    #[serde(default)]
    pub parent_tool_use_id: Option<String>,
    #[serde(default, deserialize_with = "null_default")]
    pub event: StreamEvent,
}

#[derive(Debug, Default, Deserialize)]
pub struct StreamEvent {
    #[serde(rename = "type", default, deserialize_with = "null_default")]
    pub kind: String,
    #[serde(default, deserialize_with = "null_default")]
    pub delta: Delta,
    #[serde(default, deserialize_with = "null_default")]
    pub message: MessageBody,
}

#[derive(Debug, Default, Deserialize)]
pub struct Delta {
    #[serde(rename = "type", default, deserialize_with = "null_default")]
    pub kind: String,
    #[serde(default, deserialize_with = "null_default")]
    pub text: String,
    #[serde(default, deserialize_with = "null_default")]
    pub thinking: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct MessageFrame {
    #[serde(default)]
    pub parent_tool_use_id: Option<String>,
    #[serde(default)]
    pub uuid: Option<String>,
    #[serde(default, deserialize_with = "null_default")]
    pub message: MessageBody,
    #[serde(default)]
    pub error: Option<String>,
    /* top level of a tool result's user frame */
    #[serde(default)]
    pub tool_use_result: Option<Value>,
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
    #[serde(rename = "type", default, deserialize_with = "null_default")]
    pub kind: String,
    #[serde(default, deserialize_with = "null_default")]
    pub text: String,
    #[serde(default, deserialize_with = "null_default")]
    pub thinking: String,
    #[serde(default, deserialize_with = "null_default")]
    pub id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub name: String,
    #[serde(default)]
    pub input: Value,
    #[serde(default, deserialize_with = "null_default")]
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
    #[serde(default, deserialize_with = "null_default")]
    pub subtype: String,
    #[serde(default, deserialize_with = "null_default")]
    pub is_error: bool,
    #[serde(default)]
    pub result: Option<String>,
    #[serde(default, deserialize_with = "null_default")]
    pub errors: Vec<Value>,
    #[serde(default, deserialize_with = "null_default")]
    pub usage: UsageBody,
    #[serde(rename = "modelUsage", default)]
    pub model_usage: Option<ModelMap>,
    #[serde(default)]
    pub model_usage_since_last_result: Option<ModelMap>,
    #[serde(default)]
    pub subagent_stats: Option<SubagentStats>,
    #[serde(default)]
    pub terminal_reason: Option<String>,
    #[serde(default)]
    pub api_error_status: Option<u64>,
    #[serde(default)]
    pub compact_result: Option<String>,
}

pub fn parse_frame(line: &str) -> Result<Frame, serde_json::Error> {
    let value: Value = match serde_json::from_str(line)
        .or_else(|_| serde_json::from_str(&repair_surrogates(line)))
    {
        Ok(value) => value,
        Err(_) if line.contains(r#""type":"result""#) => return Ok(Frame::UnreadableResult),
        Err(error) => return Err(error),
    };

    let kind = value.get("type").and_then(Value::as_str).unwrap_or("");

    let frame = match kind {
        "system" => Frame::System(serde_json::from_value(value)?),
        "stream_event" => Frame::StreamEvent(serde_json::from_value(value)?),
        "assistant" => Frame::Assistant(serde_json::from_value(value)?),
        "user" => Frame::User(serde_json::from_value(value)?),
        "result" => serde_json::from_value(value).map_or(Frame::UnreadableResult, Frame::Result),
        "control_request" => Frame::ControlRequest(serde_json::from_value(value)?),
        "control_response" => Frame::ControlResponse(serde_json::from_value(value)?),
        "command_lifecycle" => Frame::Lifecycle(serde_json::from_value(value)?),
        "rate_limit_event" => Frame::RateLimit(value),
        other => Frame::Other(other.to_owned()),
    };

    Ok(frame)
}

#[cfg(test)]
#[path = "wire-tests.rs"]
mod tests;
