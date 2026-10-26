use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId, TransferId};
use crate::transfer_manifest::{Locked, MovedBlock};

/* target begin: creates the worktree and a hidden inbox, safe to resend */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeginInbox {
    pub conversation_id: ConversationId,
    pub source_name: String,
    pub source_conversation_id: ConversationId,
    pub locked: Locked,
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageBlocks {
    /* position of the first block in the page, from 1 */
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
