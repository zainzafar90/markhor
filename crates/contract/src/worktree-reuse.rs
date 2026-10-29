use serde::{Deserialize, Serialize};

use crate::ids::{EnvironmentId, WorktreeId};

/* clean, unmerged, and no open chat is attached */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReusableWorktree {
    pub worktree_id: WorktreeId,
    pub branch: String,
    pub base_branch: String,
    pub path: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReusableList {
    pub environment_id: EnvironmentId,
    pub worktrees: Vec<ReusableWorktree>,
}
