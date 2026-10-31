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
    /* the same id again, or the derived id after a failed run */
    Retry,
    MarkDone,
    Cancel,
    /* cancel the unknown one, then send its text under a derived id */
    SendAsNew,
    /* stop sending an unacknowledged message */
    Stop,
    /* let go of an unacknowledged message the server does not hold */
    Discard,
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
    /* offer set_aside_saved_messages beside the reason */
    pub saved_unreadable: bool,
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
