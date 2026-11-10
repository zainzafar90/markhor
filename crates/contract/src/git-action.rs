use serde::{Deserialize, Serialize};

use crate::git_status::ChecksSummary;
use crate::ids::{ConversationId, EnvironmentId};

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitActionKind {
    Commit,
    Push,
    OpenPr,
    Merge,
    Publish,
    Switch,
    NewBranch,
    Fetch,
    Pull,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitPhase {
    Branch,
    Commit,
    Push,
    Pr,
    Merge,
    Fetch,
    Pull,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitPhaseState {
    Started,
    Done,
    Failed,
}

/* journaled so every device sees the phase */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitProgress {
    pub action: GitActionKind,
    pub phase: GitPhase,
    pub state: GitPhaseState,
}

/* confirmed answers confirm_required; branch_off branches first */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitCommitBody {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub confirmed: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub branch_off: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitPushBody {
    #[serde(default, skip_serializing_if = "is_false")]
    pub confirmed: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub branch_off: bool,
}

/* fetch and pull take nothing; pull is fast-forward only */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitSyncBody {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitPrBody {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitMergeBody {
    /* the PR and head the user saw */
    pub pr_number: u64,
    pub head: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub confirmed: bool,
    /* none means the remembered or default method */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<MergeMethod>,
    /* seen checks; worse now needs new yes */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checks: Option<ChecksSummary>,
}

/* local merge of a worktree branch */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitMergeBaseBody {
    /* the base seen; a moved base is refused */
    pub base: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MergeMethod {
    Merge,
    Squash,
    Rebase,
}

/* what the repo allows, and the plain-press method */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitMergeOptions {
    pub allowed: Vec<MergeMethod>,
    pub default: MergeMethod,
}

/* switch and new branch share it */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitBranchBody {
    pub name: String,
}

/* done false means there was nothing to do */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitActionReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub action: GitActionKind,
    pub done: bool,
    pub branch: Option<String>,
    pub commit: Option<String>,
    pub pr_url: Option<String>,
    pub pr_number: Option<u64>,
    /* the host queued the merge; not yet merged */
    #[serde(default, skip_serializing_if = "is_false")]
    pub queued: bool,
}
