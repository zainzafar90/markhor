use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId, WorktreeId};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenameBranch {
    pub branch: String,
}

/* a rename records a new worktree row, so the id changes */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchRenamedReply {
    pub environment_id: EnvironmentId,
    pub worktree_id: WorktreeId,
    pub branch: String,
}

/* the counts the person confirmed; a change since refuses */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForceRemove {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirmation: Option<String>,
    pub uncommitted: u32,
    pub unpushed: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForceRemoveReply {
    pub environment_id: EnvironmentId,
    pub worktree_id: WorktreeId,
    pub recovery_ref: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedFolderReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub cwd: String,
    pub worktree_id: Option<WorktreeId>,
}

/* journaled when a chat's folder changes */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderChanged {
    pub previous_cwd: String,
    pub cwd: String,
    pub worktree_id: Option<WorktreeId>,
}
