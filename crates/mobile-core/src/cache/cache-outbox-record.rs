use markhor_contract::command::SubmitCommand;
use markhor_contract::ids::CommandId;
use markhor_contract::write::CreateConversation;
use serde::{Deserialize, Serialize};

/* a record without this number was written by an older build */
pub const FORMAT: u32 = 3;

/* Deliver is retried by the worker; Held waits for the user */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    #[default]
    Deliver,
    Held,
}

/* what the pending row shows for an attachment */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredFile {
    pub attachment_id: String,
    pub name: String,
    pub mime: String,
    pub is_image: bool,
    pub size: u64,
}

impl StoredFile {
    pub fn unnamed(attachment_id: String) -> Self {
        Self {
            attachment_id,
            name: "attachment".to_owned(),
            mime: String::new(),
            is_image: false,
            size: 0,
        }
    }
}

/* a send the server has not acknowledged, kept under its command id */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredSend {
    pub origin: String,
    pub conversation_id: String,
    pub command: SubmitCommand,
    #[serde(default)]
    pub format: u32,
    /* the pairing that wrote it; only that pairing may send it */
    #[serde(default)]
    pub pairing_id: String,
    #[serde(default)]
    pub phase: Phase,
    #[serde(default)]
    pub attempt: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<StoredFile>,
    /* round 2 only: the server row of this id is the replacement's */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaced_by: Option<CommandId>,
    /* a new chat whose create is not confirmed; the send waits for it */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub create: Option<CreateConversation>,
    /* held after unconfirmed retries: a reconnect tries again */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stalled: bool,
    #[serde(skip)]
    pub in_flight: bool,
}

impl StoredSend {
    pub fn new(
        origin: String,
        pairing_id: String,
        conversation_id: String,
        command: SubmitCommand,
        files: Vec<StoredFile>,
    ) -> Self {
        Self {
            origin,
            conversation_id,
            command,
            format: FORMAT,
            pairing_id,
            phase: Phase::Deliver,
            attempt: 0,
            files,
            replaced_by: None,
            create: None,
            stalled: false,
            in_flight: false,
        }
    }

    pub fn with_create(mut self, body: CreateConversation) -> Self {
        self.create = Some(body);
        self
    }

    pub fn id(&self) -> String {
        self.command.command_id.to_string()
    }

    /* an older record is held for the user, never sent on its own */
    pub fn settle_format(&mut self) {
        if self.format != FORMAT {
            self.format = FORMAT;
            self.phase = Phase::Held;
        }
    }

    /* the pairing that wrote it, or one from before pairing ids */
    pub fn belongs_to(&self, pairing_id: &str) -> bool {
        self.pairing_id == pairing_id || self.pairing_id.is_empty()
    }
}
