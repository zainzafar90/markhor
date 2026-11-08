use serde::{Deserialize, Serialize};

use crate::ids::{AttachmentId, ConversationId, EnvironmentId};

pub const MAX_FILES_PER_MESSAGE: usize = 20;
pub const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;
pub const MAX_FILE_BYTES: u64 = 25 * 1024 * 1024;
pub const MAX_MESSAGE_BYTES: u64 = 50 * 1024 * 1024;
pub const MAX_THUMBNAIL_BYTES: usize = 30 * 1024;
pub const MAX_CHUNK_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_NAME_CHARS: usize = 255;

/* sent to the agent when text is empty */
pub const IMAGE_ONLY_TEXT: &str = "See the attached image(s).";
pub const FILE_ONLY_TEXT: &str = "See the attached file(s).";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentKind {
    Image,
    File,
}

/* what a message carries: never the bytes */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentRef {
    pub attachment_id: AttachmentId,
    pub name: String,
    pub mime: String,
    pub kind: AttachmentKind,
    pub size: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub thumbnail: bool,
    /* image sent as a plain file */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub as_file: bool,
}

/* idempotent by attachment_id; bytes follow in chunks */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewAttachment {
    pub attachment_id: AttachmentId,
    pub name: String,
    pub mime: String,
    pub kind: AttachmentKind,
    pub size: u64,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    /* base64 JPEG, PNG or WebP, 320 px */
    #[serde(default)]
    pub thumbnail: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UploadState {
    Uploading,
    Ready,
    Claimed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentStatus {
    pub environment_id: EnvironmentId,
    pub attachment: AttachmentRef,
    /* bytes stored; resume from here */
    pub received: u64,
    pub state: UploadState,
}

/* the chat that will send the copy; none keeps the owner */
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyAttachment {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<ConversationId>,
}
