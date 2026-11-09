use serde::{Deserialize, Serialize};

use crate::ids::{AccountId, ConversationId, EnvironmentId, TransferId};
use crate::transfer_manifest::{Locked, MovedBlock};

/* target begin: creates worktree and hidden inbox; resend-safe */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeginInbox {
    pub conversation_id: ConversationId,
    pub source_name: String,
    pub source_conversation_id: ConversationId,
    pub locked: Locked,
    /* the target's own account; absent: its Default */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<AccountId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InboxState {
    /* never began here */
    Absent,
    Staged,
    Applied,
    Committed,
    Aborted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboxStatus {
    pub environment_id: EnvironmentId,
    pub transfer_id: TransferId,
    pub state: InboxState,
    pub staged_blocks: u64,
    pub conversation_id: Option<ConversationId>,
    /* sizes already held; absent from an older target */
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub staged_files: Vec<StagedFile>,
}

/* patch or att-<id> */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedFile {
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageBlocks {
    /* position of the first block, from 1 */
    pub first: u64,
    pub blocks: Vec<MovedBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommitInbox {
    pub expected_blocks: u64,
}

/* source finish: archive read-only with a link forward */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinishMove {
    pub target_name: String,
    pub target_conversation_id: ConversationId,
}
