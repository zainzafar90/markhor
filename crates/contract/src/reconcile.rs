use serde::{Deserialize, Serialize};
use tokio::sync::oneshot;

use crate::ids::{CommandId, NativeSessionId, RunId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconcileRequest {
    /* the per-turn id adapters derive and send */
    pub run_id: RunId,
    pub native_session_id: NativeSessionId,
    pub cwd: String,
    /* exactly what the agent was sent */
    pub prompt: String,
    pub dispatched_at: String,
    pub resume: bool,
    /* agent reported this session, so history exists */
    pub started: bool,
    /* steers sent to this run, delivered or not */
    pub steers: Vec<CommandId>,
    /* the run's text the chat already shows */
    pub shown_text: String,
    /* the account's config folder; none: the Default account */
    pub config_dir: Option<std::path::PathBuf>,
    /* history position taken before dispatch; none: use times */
    pub transcript_boundary: Option<u64>,
}

/* what an adapter needs to mark its history before a turn */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundaryAsk {
    pub native_session_id: NativeSessionId,
    pub cwd: String,
    pub config_dir: Option<std::path::PathBuf>,
}

impl ReconcileRequest {
    /* the agent's own history must hold this session */
    pub fn history_expected(&self) -> bool {
        self.resume || self.started
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reconciled {
    NotStarted {
        evidence: String,
    },
    Completed {
        evidence: String,
        text: Option<String>,
    },
    Interrupted {
        evidence: String,
        /* what the agent wrote before it stopped */
        text: Option<String>,
    },
    Unknown {
        reason: String,
    },
}

impl Reconciled {
    pub fn outcome(&self) -> ReconcileOutcome {
        match self {
            Self::NotStarted { .. } => ReconcileOutcome::NotStarted,
            Self::Completed { .. } => ReconcileOutcome::Completed,
            Self::Interrupted { .. } => ReconcileOutcome::Interrupted,
            Self::Unknown { .. } => ReconcileOutcome::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReconcileOutcome {
    NotStarted,
    Completed,
    Interrupted,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryNote {
    pub outcome: ReconcileOutcome,
    pub evidence: String,
}

/* adapters without history support answer this */
pub fn unsupported() -> oneshot::Receiver<Reconciled> {
    let (sender, receiver) = oneshot::channel();

    let _ = sender.send(Reconciled::Unknown {
        reason: "this agent can't be checked yet".to_owned(),
    });

    receiver
}
