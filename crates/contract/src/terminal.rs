use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId, TerminalId};

pub const MAX_INPUT_BYTES: usize = 64 * 1024;
pub const KEPT_OUTPUT_BYTES: usize = 1024 * 1024;
pub const MAX_PER_CHAT: usize = 4;
pub const MAX_PER_SERVER: usize = 12;
pub const MAX_COLS: u16 = 500;
pub const MAX_ROWS: u16 = 200;

/* the id makes a retried open replay */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenTerminal {
    pub terminal_id: TerminalId,
    pub cols: u16,
    pub rows: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndReason {
    Exited,
    Closed,
    ChatArchived,
    Idle,
    ServerStopped,
}

/* exit_code is absent when the shell was ended by us */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminalEnd {
    pub reason: EndReason,
    pub exit_code: Option<i32>,
}

/* ended is null while the shell lives */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminalInfo {
    pub terminal_id: TerminalId,
    pub conversation_id: ConversationId,
    pub cols: u16,
    pub rows: u16,
    /* a process other than the shell holds the foreground */
    pub busy: bool,
    pub started_at: String,
    pub ended: Option<TerminalEnd>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub terminal: TerminalInfo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalList {
    pub environment_id: EnvironmentId,
    pub terminals: Vec<TerminalInfo>,
}

/* seq counts writes per client_id; a repeat types nothing */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminalInput {
    pub client_id: String,
    pub seq: u64,
    /* base64 of the raw bytes, at most MAX_INPUT_BYTES */
    pub data: String,
}

/* applied is false for a repeat; next_seq is what the server expects */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalInputReply {
    pub environment_id: EnvironmentId,
    pub applied: bool,
    pub next_seq: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResizeTerminal {
    pub cols: u16,
    pub rows: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminalPermission {
    Allowed,
    DeviceOff,
    PublicBind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminalDevice {
    pub device_id: String,
    pub name: String,
    pub enabled: bool,
}

/* devices are listed only to a caller that may use terminals */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalAccess {
    pub environment_id: EnvironmentId,
    pub permission: TerminalPermission,
    pub devices: Vec<TerminalDevice>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetDeviceTerminal {
    pub enabled: bool,
}

/* stream event output: offset is where the chunk starts */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputChunk {
    pub offset: u64,
    pub data: String,
}

/* stream event snapshot: offset is where output continues */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputSnapshot {
    pub offset: u64,
    /* earlier output no longer exists */
    pub dropped: bool,
    pub data: String,
}
