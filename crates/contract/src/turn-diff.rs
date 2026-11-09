use serde::{Deserialize, Serialize};

use crate::checkpoint::CheckpointReason;
use crate::git::{DiffFileStatus, DiffPatch};
use crate::ids::{ConversationId, EnvironmentId, RunId};

/* what the stored checkpoints of a turn allow */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnState {
    /* start and end saved */
    Ready,
    /* start saved, the turn is still going */
    Running,
    /* the end is the next turn's start */
    StandIn,
    /* start saved, the turn never reached an end */
    Unfinished,
    /* no start tree; reason says why */
    NotSaved,
    /* trees pruned past retention */
    Dropped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeadMove {
    pub from: String,
    pub to: String,
}

/* read from stored rows, never git */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnSummary {
    pub run_id: RunId,
    /* 1 for the first turn with a checkpoint */
    pub number: u32,
    /* the prompt's first line, cut short */
    pub prompt: String,
    pub state: TurnState,
    pub reason: Option<CheckpointReason>,
    /* a start tree exists, whatever state says */
    #[serde(default)]
    pub start_saved: bool,
    pub files: u64,
    pub added: u64,
    pub deleted: u64,
    /* paths checkpoints did not track */
    pub skipped: u64,
    pub head_moved: Option<HeadMove>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnList {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    /* oldest first */
    pub turns: Vec<TurnSummary>,
}

/* where a turn diff stops */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TurnUntil {
    /* the end of the turn it starts at */
    End,
    /* the end of a later turn */
    Run { run_id: RunId },
    /* the folder as it is now, read-only */
    Now,
}

/* patch loads on demand */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnFile {
    pub path: String,
    pub old_path: Option<String>,
    /* hex bytes of a non-utf-8 name */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_hex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub old_path_hex: Option<String>,
    pub status: DiffFileStatus,
    /* counts are null for binary files */
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
    pub binary: bool,
    /* whole-file adds and deletes only */
    pub too_large: bool,
}

/* file list only; caps as the chat diff */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnDiffReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub from_run_id: RunId,
    pub until: TurnUntil,
    /* the end shown is the next turn's start */
    pub stands_in: bool,
    pub head_moved: Option<HeadMove>,
    /* patches of a now diff read against it */
    pub tree: String,
    pub files: Vec<TurnFile>,
    /* totals cover every changed file, shown or not */
    pub total_files: u64,
    pub additions: u64,
    pub deletions: u64,
    pub truncated: bool,
    /* untracked paths; never shown as unchanged */
    pub skipped: Vec<String>,
    pub skipped_total: u64,
}

/* text, binary or too_large, as the chat diff */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnPatchReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub path: String,
    pub patch: DiffPatch,
}
