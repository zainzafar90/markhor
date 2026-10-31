use serde::{Deserialize, Serialize};

use crate::ids::{EnvironmentId, ProjectId};
use crate::write::ConversationMode;

/* idle_days null: the idle rule is off */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeSettings {
    pub environment_id: EnvironmentId,
    pub worktree_branch_prefix: String,
    pub worktrees_root: Option<String>,
    pub previous_roots: Vec<String>,
    pub cleanup_after_merge: bool,
    pub idle_days: Option<u32>,
}

/* absent keeps; empty resets; zero idle_days disables */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetWorktreeSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree_branch_prefix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktrees_root: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cleanup_after_merge: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_days: Option<u32>,
}

/* project-relative paths copied into each new worktree */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectEnvCopy {
    pub environment_id: EnvironmentId,
    pub project_id: ProjectId,
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetProjectEnvCopy {
    pub paths: Vec<String>,
}

/* base null: the project's checked-out branch */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectNewChats {
    pub environment_id: EnvironmentId,
    pub project_id: ProjectId,
    pub start_in: ConversationMode,
    pub base: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetProjectNewChats {
    pub start_in: ConversationMode,
    #[serde(default)]
    pub base: Option<String>,
}
