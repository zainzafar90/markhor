use serde::{Deserialize, Serialize};

use crate::ids::{NativeSessionId, RunId};

/* where the next turn's native session forks from the old one */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionCut {
    /* first dropped turn; none: a tail pin, nothing is dropped */
    pub drops_run: Option<RunId>,
    /* the agent's last kept point; with no dropped turn: the tail, inclusive */
    pub keep_until: Option<String>,
    /* the id a forked session takes, where the agent lets us pick */
    pub new_session_id: NativeSessionId,
    /* exactly that one turn goes: an agent may guard the range */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub single: bool,
}

/* stored on the chat until a turn starts from it */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StoredCut {
    /* before the first turn: the next turn starts a new session */
    Fresh {
        new_session_id: NativeSessionId,
    },
    Fork {
        source_session_id: NativeSessionId,
        cut: SessionCut,
    },
}

/* what an adapter needs to find its cut point */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutQuery {
    pub cwd: String,
    /* the session the turns live in now */
    pub native_session_id: NativeSessionId,
    pub drops_run: RunId,
    /* the native ref stored for the last kept turn, when known */
    pub kept_ref: Option<String>,
    /* the account's config folder; none: the Default account */
    pub config_dir: Option<std::path::PathBuf>,
}

/* what an adapter needs to find where one finished turn ends */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailQuery {
    pub cwd: String,
    /* the session the turn lives in now */
    pub native_session_id: NativeSessionId,
    pub run_id: RunId,
    /* every later run of the chat, hidden or not */
    pub later_runs: Vec<RunId>,
    /* the native ref stored for this turn, when known */
    pub kept_ref: Option<String>,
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

/* Some: resolved now; None: the adapter finds it when it forks */
pub type CutPoint = Option<String>;
