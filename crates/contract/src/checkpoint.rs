use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ids::{EnvironmentId, RunId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckpointKind {
    Start,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckpointStatus {
    Ready,
    /* saved, but some files were skipped */
    Partial,
    Missing,
    Error,
    /* trees pruned past the retention cap */
    Dropped,
}

/* why a checkpoint is not Ready */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckpointReason {
    NotGit,
    NoProject,
    TimedOut,
    TooBig,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
    Renamed,
}

/* one path a turn changed, start to end */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChange {
    pub path: String,
    pub kind: ChangeKind,
    pub from: Option<String>,
    /* exact name bytes in hex; only when not utf-8 */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_hex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_hex: Option<String>,
    pub added: u64,
    pub deleted: u64,
}

/* rows stay small; trees live in the store */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointFacts {
    pub kind: CheckpointKind,
    pub status: CheckpointStatus,
    pub reason: Option<CheckpointReason>,
    pub tree_id: Option<String>,
    pub head: Option<String>,
    pub skipped: u64,
    /* end only: totals of the file summary */
    pub files: u64,
    pub added: u64,
    pub deleted: u64,
    /* an end made from the next turn's start */
    pub standin: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestoreAction {
    Write,
    Delete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestoreState {
    Clean,
    /* differs from the agent's last turn */
    ChangedSince,
    /* the saved content is gone from the store */
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestoreReason {
    /* skipped when the turn began */
    NotSaved,
    /* the saved content left the store */
    ContentPruned,
    /* disk file not safely readable */
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoreFile {
    pub path: String,
    pub identity: String,
    pub action: RestoreAction,
    pub state: RestoreState,
    /* why an unavailable file is */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<RestoreReason>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RestoreSelection {
    pub path: String,
    pub identity: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RestoreRequest {
    /* a resend returns the first result */
    pub request_id: Uuid,
    pub run_id: RunId,
    pub paths: Vec<RestoreSelection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoreDone {
    pub environment_id: EnvironmentId,
    pub restore_id: Uuid,
    pub restored: u64,
}
