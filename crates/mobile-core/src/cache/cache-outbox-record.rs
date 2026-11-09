use markhor_contract::attachment::{AttachmentKind, AttachmentStatus};
use markhor_contract::command::SubmitCommand;
use markhor_contract::harness::Harness;
use markhor_contract::write::CreateConversation;
use serde::{Deserialize, Serialize};

/* Deliver retries; Held waits for the user */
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

    /* real files are never empty */
    pub fn is_unnamed(&self) -> bool {
        self.size == 0
    }

    pub fn from_status(status: &AttachmentStatus) -> Self {
        let file = &status.attachment;

        Self {
            attachment_id: file.attachment_id.to_string(),
            name: file.name.clone(),
            mime: file.mime.clone(),
            is_image: file.kind == AttachmentKind::Image,
            size: file.size,
        }
    }
}

/* kept under its command id */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredSend {
    pub origin: String,
    pub conversation_id: String,
    pub command: SubmitCommand,
    /* only the writing pairing may send it */
    pub pairing_id: String,
    #[serde(default)]
    pub phase: Phase,
    #[serde(default)]
    pub attempt: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<StoredFile>,
    /* unconfirmed create; the send waits for it */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub create: Option<CreateConversation>,
    /* held after unconfirmed retries: a reconnect tries again */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stalled: bool,
    /* names the card when the chat is unlisted */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub harness: Option<Harness>,
    /* server refused it; discard only */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rejected: Option<String>,
    #[serde(skip)]
    pub in_flight: bool,
    /* Retry waits while a discard is out */
    #[serde(skip)]
    pub discarding: bool,
    /* admission generation of this copy */
    #[serde(skip)]
    pub admitted: u64,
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
            pairing_id,
            phase: Phase::Deliver,
            attempt: 0,
            files,
            create: None,
            stalled: false,
            harness: None,
            rejected: None,
            in_flight: false,
            discarding: false,
            admitted: 0,
        }
    }

    pub fn with_create(mut self, body: CreateConversation) -> Self {
        self.harness = body.harness;
        self.create = Some(body);

        self
    }

    pub fn id(&self) -> String {
        self.command.command_id.to_string()
    }

    pub fn belongs_to(&self, pairing_id: &str) -> bool {
        self.pairing_id == pairing_id
    }
}
