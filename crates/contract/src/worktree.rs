use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId, ProjectId, WorktreeId};

/* branch: an in-folder chat's PR branch, no folder */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeKind {
    Folder,
    Branch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeState {
    Active,
    Merged,
    Abandoned,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worktree {
    pub worktree_id: WorktreeId,
    pub project_id: ProjectId,
    pub conversation_id: ConversationId,
    pub kind: WorktreeKind,
    pub path: String,
    pub branch: String,
    pub base_branch: String,
    pub base_commit: String,
    pub state: WorktreeState,
    pub pr_url: Option<String>,
    pub pr_number: Option<u64>,
    pub created_at: String,
}

/* journaled on create; state starts active */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeFacts {
    pub worktree_id: WorktreeId,
    pub project_id: ProjectId,
    pub kind: WorktreeKind,
    pub path: String,
    pub branch: String,
    pub base_branch: String,
    pub base_commit: String,
}

/* git counts null when git could not tell */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeStatus {
    #[serde(flatten)]
    pub worktree: Worktree,
    pub uncommitted: Option<u32>,
    pub unpushed: Option<u32>,
    pub size_bytes: Option<u64>,
    /* the 5 s cap stopped the count early */
    #[serde(default, skip_serializing_if = "is_false")]
    pub size_approx: bool,
    /* newest file change; absent until measured */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_file_change: Option<String>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

/* on disk under .markhor-worktrees, never stored */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UntrackedWorktree {
    pub project_id: ProjectId,
    pub path: String,
    pub branch: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeList {
    pub environment_id: EnvironmentId,
    pub worktrees: Vec<WorktreeStatus>,
    pub untracked: Vec<UntrackedWorktree>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeepReason {
    UncommittedChanges,
    UnpushedCommits,
    NotMerged,
    RunActive,
    TerminalOpen,
    Shared,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum RemoveOutcome {
    Removed,
    Kept { reasons: Vec<KeepReason> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeRemoval {
    pub worktree_id: WorktreeId,
    #[serde(flatten)]
    pub outcome: RemoveOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoveWorktreeReply {
    pub environment_id: EnvironmentId,
    #[serde(flatten)]
    pub removal: WorktreeRemoval,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeStateChange {
    pub worktree_id: WorktreeId,
    pub state: WorktreeState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreePublished {
    pub worktree_id: WorktreeId,
    pub commit: String,
    pub pr_url: Option<String>,
    pub pr_number: Option<u64>,
}
