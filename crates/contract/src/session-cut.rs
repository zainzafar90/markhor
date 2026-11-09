use serde::{Deserialize, Serialize};

use crate::ids::{NativeSessionId, RunId};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionCut {
    /* none: a tail pin, nothing dropped */
    pub drops_run: Option<RunId>,
    /* last kept point; the tail when none dropped */
    pub keep_until: Option<String>,
    /* used where the agent lets us pick */
    pub new_session_id: NativeSessionId,
    /* exactly one turn goes; agents may guard ranges */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub single: bool,
}

/* stored until a turn starts from it */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StoredCut {
    /* next turn starts a new session */
    Fresh {
        new_session_id: NativeSessionId,
    },
    Fork {
        source_session_id: NativeSessionId,
        cut: SessionCut,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutQuery {
    pub cwd: String,
    /* the session the turns live in now */
    pub native_session_id: NativeSessionId,
    pub drops_run: RunId,
    /* stored native ref of last kept turn */
    pub kept_ref: Option<String>,
    /* stored native ref of the dropped turn */
    pub dropped_ref: Option<String>,
    /* the last kept turn; none: not asked for */
    pub kept_run: Option<RunId>,
    /* every later run, hidden or not */
    pub later_runs: Vec<RunId>,
    /* stored native refs of the later runs */
    pub later_refs: Vec<String>,
    /* the account's config folder; none: the Default account */
    pub config_dir: Option<std::path::PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailQuery {
    pub cwd: String,
    /* the session the turn lives in now */
    pub native_session_id: NativeSessionId,
    pub run_id: RunId,
    /* every later run, hidden or not */
    pub later_runs: Vec<RunId>,
    /* stored native ref of this turn, if known */
    pub kept_ref: Option<String>,
    /* stored native refs of the later runs */
    pub later_refs: Vec<String>,
    pub config_dir: Option<std::path::PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CutError {
    #[error("this agent cannot rewind a chat")]
    Unsupported,
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Unreadable(String),
}

/* None: the adapter finds it when forking */
pub type CutPoint = Option<String>;
