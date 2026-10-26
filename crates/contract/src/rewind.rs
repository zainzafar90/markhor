use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::checkpoint::{RestoreFile, RestoreSelection};
use crate::handoff::AgentSwitched;
use crate::ids::{BlockId, CommandId, ConversationId, EnvironmentId, RunId};
use crate::session_cut::StoredCut;
use crate::write::ConversationCreatedReply;

/* a turn is a user message that started a run */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RewindPreviewRequest {
    pub block_id: BlockId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ChatChoice {
    Available,
    Unavailable { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum FilesChoice {
    Available {
        files: Vec<RestoreFile>,
        /* paths saving skipped; restore cannot bring them back */
        skipped: Vec<String>,
    },
    Unavailable {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RewindPreview {
    pub environment_id: EnvironmentId,
    pub run_id: RunId,
    pub ordinal: u64,
    /* turns that fold away, this one included */
    pub turns: u64,
    pub chat: ChatChoice,
    pub files: FilesChoice,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RewindRequest {
    /* the rewind id; a resend returns the first result */
    pub command_id: CommandId,
    pub block_id: BlockId,
    /* ordinal of the newest user message the client shows */
    pub expected: u64,
    /* ticked paths to put back; absent: chat only */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<RestoreSelection>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RewindState {
    pub rewind_id: Uuid,
    pub from_ordinal: u64,
    pub turns: u64,
    pub files_restored: u64,
    /* offered until the next turn starts */
    pub undoable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RewindReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub state: RewindState,
    /* the message to put back in the composer */
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RewindStateReply {
    pub environment_id: EnvironmentId,
    pub rewind: Option<RewindState>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UndoRewindRequest {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RewindUndone {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub rewind_id: Uuid,
    pub files_restored: u64,
}

/* journaled; rebuild replays it to hide the same blocks */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rewound {
    pub rewind_id: Uuid,
    pub drops_run: RunId,
    /* blocks from here on fold, queued messages excepted */
    pub from_ordinal: u64,
    pub turns: u64,
    /* the checkpoint restore that went with it */
    pub restore_id: Option<Uuid>,
    pub files_restored: u64,
    /* what the chat's cut becomes; none: the agent cannot cut */
    pub cut: Option<StoredCut>,
    /* the agent of the last kept turn, when the rewind crosses a switch */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentSwitched>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForkRequest {
    /* the new chat's id; a resend returns the first result */
    pub conversation_id: ConversationId,
    /* the user message of the last turn to carry over */
    pub block_id: BlockId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForkReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub created: ConversationCreatedReply,
    pub source_conversation_id: ConversationId,
    pub copied: u64,
    /* only the last blocks were copied; the seam links back */
    pub truncated: bool,
}

/* journaled in the new chat, after conversation.created */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Forked {
    pub source_conversation_id: ConversationId,
    pub source_title: String,
    pub source_run_id: RunId,
    /* copied blocks end here in the source */
    pub up_to_ordinal: u64,
    pub copied: u64,
    pub truncated: bool,
    pub cut: Option<StoredCut>,
}
