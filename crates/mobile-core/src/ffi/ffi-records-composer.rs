use crate::ffi::ffi_records_chat::SendState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SendMode {
    Queue,
    Steer,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum SteerAvailability {
    Hidden { reason: Option<String> },
    Off { reason: String },
    Ready { run_id: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SendResolution {
    Retry,
    MarkDone,
    Cancel,
    /* the same text under a fresh command id */
    SendAsNew,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QueuedMessage {
    pub command_id: String,
    pub text: String,
    pub attachments: u32,
    pub state: SendState,
    pub can_send_now: bool,
    pub resolutions: Vec<SendResolution>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ComposerState {
    pub can_send: bool,
    pub blocked_reason: Option<String>,
    pub running: bool,
    pub offline: bool,
    pub default_mode: SendMode,
    pub steer: SteerAvailability,
    pub stop_run_id: Option<String>,
    pub stopping: bool,
    pub queued: Vec<QueuedMessage>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SendReceipt {
    pub command_id: String,
    pub mode: SendMode,
}
