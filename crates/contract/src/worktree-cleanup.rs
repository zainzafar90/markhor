use serde::{Deserialize, Serialize};

use crate::ids::{EnvironmentId, ProjectId, WorktreeId};
use crate::worktree::KeepReason;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupReason {
    Merged,
    Idle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CleanupRequest {
    pub dry_run: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<WorktreeId>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<ProjectId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupRemoved {
    pub worktree_id: WorktreeId,
    pub branch: String,
    pub path: String,
    pub reason: CleanupReason,
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupKept {
    pub worktree_id: WorktreeId,
    pub branch: String,
    pub reasons: Vec<KeepReason>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupSkipped {
    pub worktree_id: WorktreeId,
    pub reason: String,
}

/* dry run: removed lists what would go */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupReport {
    pub environment_id: EnvironmentId,
    pub dry_run: bool,
    pub removed: Vec<CleanupRemoved>,
    pub kept: Vec<CleanupKept>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped: Vec<CleanupSkipped>,
}
