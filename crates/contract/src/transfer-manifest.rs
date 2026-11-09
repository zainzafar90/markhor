use serde::{Deserialize, Serialize};

use crate::attachment::AttachmentRef;
use crate::todo_list::TodoStatus;
use crate::transfer_steps::SourceFacts;

/* one attachment that travels; bytes follow in chunks */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedAttachment {
    pub reference: AttachmentRef,
    /* base64 thumbnail, as uploaded */
    pub thumbnail: Option<String>,
    /* the source command that sent it */
    pub source_command: String,
    /* lowercase hex sha-256; absent from an older sender */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedQueued {
    pub command_id: String,
    pub text: String,
    pub model: Option<String>,
    pub attachments: Vec<AttachmentRef>,
    /* absent from an older sender: images go natively */
    #[serde(default)]
    pub images_as_files: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedTodo {
    pub text: String,
    pub status: TodoStatus,
}

/* until absent: only new output wakes the chat */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedSnooze {
    pub until: Option<String>,
}

/* lock carries the target's name for the banner */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LockRequest {
    pub target_name: String,
}

/* the manifest without blocks and bytes */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Locked {
    pub facts: SourceFacts,
    pub pinned: bool,
    pub snooze: Option<MovedSnooze>,
    /* source block ids of the bookmarked messages */
    pub bookmarks: Vec<String>,
    pub todos: Vec<MovedTodo>,
    pub queued: Vec<MovedQueued>,
    pub attachments: Vec<MovedAttachment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedBlock {
    pub source_block_id: String,
    pub kind: String,
    pub text: Option<String>,
    pub tool_id: Option<String>,
    pub name: Option<String>,
    pub input_preview: Option<String>,
    pub is_error: Option<bool>,
    pub output_preview: Option<String>,
    pub run_status: Option<String>,
    pub error: Option<String>,
    pub end_reason: Option<String>,
    pub attachments: Option<Vec<AttachmentRef>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlocksPage {
    pub blocks: Vec<MovedBlock>,
    /* pass back as after; absent: last page */
    pub next_after: Option<u64>,
}
