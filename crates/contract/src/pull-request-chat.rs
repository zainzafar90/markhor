use serde::{Deserialize, Serialize};

use crate::ids::ConversationId;

/* ported from T3 Code (MIT): apps/server/src/git/GitManager.ts preparePullRequestThread */
/* moved head is pr_head_moved */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenPrChat {
    pub conversation_id: ConversationId,
    pub head: String,
}
