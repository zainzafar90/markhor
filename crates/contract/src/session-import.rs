use serde::{Deserialize, Serialize};

use crate::harness::Harness;
use crate::ids::{BlockId, ConversationId, EnvironmentId, NativeSessionId};

/* last messages shown, plus the first user message */
pub const IMPORT_TAIL: usize = 200;
pub const IMPORT_TEXT_CAP: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportedRole {
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedMessage {
    pub role: ImportedRole,
    pub text: String,
}

/* ready rows import; unreadable rows are greyed */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum SessionReadiness {
    Ready,
    Unreadable { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRow {
    pub native_session_id: NativeSessionId,
    pub title: String,
    pub preview: Option<String>,
    /* unix milliseconds of the file's last write */
    pub modified_ms: u64,
    pub size_bytes: u64,
    /* written recently; advice, not a lock */
    pub maybe_open: bool,
    pub readiness: SessionReadiness,
    /* set by the server: already a Markhor chat */
    pub conversation_id: Option<ConversationId>,
    /* server sets: account folder label */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionList {
    pub environment_id: EnvironmentId,
    /* the machine whose files these are */
    pub host: String,
    pub harness: Harness,
    pub sessions: Vec<SessionRow>,
    pub next_cursor: Option<String>,
    /* the per-source file cap was reached */
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportSession {
    /* a retry returns the same chat */
    pub conversation_id: ConversationId,
    pub harness: Harness,
    pub native_session_id: NativeSessionId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionImportedReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    /* another request imported it first */
    pub already_imported: bool,
    pub replayed: bool,
}

/* journaled once per imported chat */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionImported {
    pub harness: Harness,
    pub native_session_id: NativeSessionId,
    pub source_path: String,
    pub total: u64,
    pub shown: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedBlock {
    pub block_id: BlockId,
    pub role: ImportedRole,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportInfo {
    pub harness: Harness,
    pub native_session_id: NativeSessionId,
    pub shown: u64,
    pub skipped: u64,
    pub imported_at: String,
    /* the agent's file changed outside Markhor just now */
    pub terminal_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportStatusReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    /* null: born in Markhor */
    pub import: Option<ImportInfo>,
}

pub fn imported_block_id(conversation_id: ConversationId, index: usize) -> BlockId {
    BlockId(format!("imp:{conversation_id}:{index}"))
}
