use serde::{Deserialize, Serialize};

use crate::ids::{BlockId, ConversationId, EnvironmentId};

/* the user message to mark or unmark */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookmarkChange {
    pub block_id: BlockId,
    pub bookmarked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkReply {
    pub environment_id: EnvironmentId,
    /* the message already had this state */
    pub replayed: bool,
    pub conversation_id: ConversationId,
    pub block_id: BlockId,
    pub bookmarked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkEntry {
    pub block_id: BlockId,
    pub ordinal: u64,
    /* one plain line of the message */
    pub prompt: String,
    pub bookmarked_at: String,
}

/* newest bookmark first */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkList {
    pub environment_id: EnvironmentId,
    pub bookmarks: Vec<BookmarkEntry>,
}
