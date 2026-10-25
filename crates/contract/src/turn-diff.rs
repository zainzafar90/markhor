use serde::{Deserialize, Serialize};

use crate::checkpoint::CheckpointReason;
use crate::git::DiffFile;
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

/* one row per turn; read from stored rows, no git */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnSummary {
    pub run_id: RunId,
    /* 1 for the chat's first turn with a checkpoint */
    pub number: u32,
    /* the prompt's first line, cut short */
    pub prompt: String,
    pub state: TurnState,
    pub reason: Option<CheckpointReason>,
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

/* start tree against end tree; same files and caps as the chat diff */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnDiffReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub from_run_id: RunId,
    pub until: TurnUntil,
    /* the end shown is the next turn's start */
    pub stands_in: bool,
    pub head_moved: Option<HeadMove>,
    pub files: Vec<DiffFile>,
    /* totals cover every changed file, shown or not */
    pub total_files: u64,
    pub additions: u64,
    pub deletions: u64,
    pub truncated: bool,
    /* paths checkpoints did not track; never shown as unchanged */
    pub skipped: Vec<String>,
    pub skipped_total: u64,
}
