use serde::{Deserialize, Serialize};

use crate::handoff::PendingSwitch;
use crate::ids::{ConversationId, TransferId};
use crate::transfer_manifest::MovedBlock;

/* journaled on the target at commit */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedIn {
    pub transfer_id: TransferId,
    pub source_name: String,
    pub source_conversation_id: ConversationId,
    pub pending: PendingSwitch,
    pub blocks: u64,
}

/* block ids derive from new chat and position */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedBlocks {
    pub first: u64,
    pub blocks: Vec<MovedBlock>,
}

/* journaled on the source when it is archived */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedOut {
    pub transfer_id: TransferId,
    pub target_name: String,
    pub target_conversation_id: ConversationId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveDirection {
    From,
    To,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveStage {
    Moving,
    Moved,
}

/* on chats moving, moved away, or arrived */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMove {
    pub transfer_id: TransferId,
    pub direction: MoveDirection,
    pub stage: MoveStage,
    pub machine: String,
    pub other_conversation_id: Option<ConversationId>,
    /* arrived chat only: branch name was taken */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch_note: Option<String>,
}
