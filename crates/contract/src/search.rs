use serde::{Deserialize, Serialize};

use crate::ids::{BlockId, ConversationId, EnvironmentId};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchResults {
    pub environment_id: EnvironmentId,
    pub query: String,
    pub hits: Vec<SearchHit>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHit {
    pub conversation_id: ConversationId,
    pub block_id: BlockId,
    pub ordinal: u64,
    pub kind: SearchHitKind,
    pub snippet: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchHitKind {
    UserText,
    AssistantText,
    Tool,
}
