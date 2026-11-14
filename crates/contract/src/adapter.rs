use tokio::sync::{mpsc, oneshot, watch};

use crate::acp_agent::AcpAgentId;
pub use crate::adapter_event::AdapterEvent;
pub use crate::adapter_notes::{AdapterNote, AdapterNotes, Recorded, RecordedResult};
pub use crate::adapter_probe::{ProbeError, ProbeReply, probe_answer};
use crate::agent_commands::AgentCommand;
use crate::agent_controls::TurnControls;
use crate::agent_mcp::TurnSpawn;
use crate::background_task::{BackgroundPoll, polled};
use crate::chat_settings::Subagents;
use crate::context_window::is_compact_command;
use std::path::Path;

use crate::ids::{ConversationId, NativeSessionId, RunId};
use crate::mcp_server_state::McpLoginAsk;
use crate::model_list::ProbedModels;
use crate::project::ReferenceDir;
use crate::reconcile::{BoundaryAsk, ReconcileRequest, Reconciled, unsupported};
pub use crate::session_cut::{CutError, CutPoint, CutQuery, SessionCut, TailQuery};
use crate::session_store::SessionStore;
pub use crate::turn_input::{
    ApprovalAnswer, ApprovalDecision, QuestionAnswer, SteerInput, TurnImage,
};
use crate::usage_limits::{LimitsSource, ObservedLimits};
use crate::warm::{WarmActivity, WarmRelease, released};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub steer: bool,
    pub interrupt: bool,
    pub model_in_place: bool,
    pub fork: bool,
    /* keeps project reference folders read-only */
    pub references: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnRequest {
    pub run_id: RunId,
    /* parks and finds a warm agent */
    pub conversation_id: ConversationId,
    pub cwd: String,
    pub text: String,
    /* native image input; files ride in text */
    pub images: Vec<TurnImage>,
    pub model: Option<String>,
    pub native_session_id: NativeSessionId,
    pub resume: bool,
    /* read-only folders; deny writes to them */
    pub references: Vec<ReferenceDir>,
    /* off: the agent cannot spawn its own */
    pub subagents: Subagents,
    pub controls: TurnControls,
    /* park the agent after a clean end */
    pub keep_warm: bool,
    /* forks the resumed session; old one untouched */
    pub cut: Option<SessionCut>,
    pub spawn: TurnSpawn,
}

impl TurnRequest {
    /* the agent's own compaction, not a prompt */
    pub fn compacts(&self) -> bool {
        is_compact_command(&self.text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnEndStatus {
    Completed,
    Failed,
    Interrupted,
    Unknown,
}

#[derive(Debug, thiserror::Error)]
pub enum AdapterError {
    #[error("agent binary not found: {0}")]
    BinaryNotFound(String),
    #[error("failed to spawn agent: {0}")]
    Spawn(String),
    #[error("invalid turn request: {0}")]
    InvalidRequest(String),
    /* a plain sentence: the CLI is too old */
    #[error("{0}")]
    Unsupported(String),
    /* a plain sentence; the input stays untouched */
    #[error("{0}")]
    Overloaded(#[from] crate::agent_input_limits::InputOverload),
}

pub struct TurnHandle {
    pub events: mpsc::Receiver<AdapterEvent>,
    pub interrupt: watch::Sender<bool>,
    pub decisions: mpsc::Sender<ApprovalDecision>,
    pub answers: mpsc::Sender<QuestionAnswer>,
    /* undelivered at end: the server requeues them */
    pub steers: mpsc::Sender<SteerInput>,
    /* task ids to stop; None: no per-sub-agent stop */
    pub stops: Option<mpsc::Sender<String>>,
    /* the agent's process group, for crash cleanup */
    pub process_group: Option<u32>,
}

impl TurnHandle {
    pub fn request_interrupt(&self) {
        self.interrupt.send_replace(true);
    }
}

pub trait Adapter: Send + Sync {
    fn capabilities(&self) -> Capabilities;

    /* only the acp directory tells its agents apart */
    fn capabilities_for(&self, _agent: Option<&AcpAgentId>) -> Capabilities {
        self.capabilities()
    }

    /* refusals here leave a parked agent untouched */
    fn validate_turn(&self, _request: &TurnRequest) -> Result<(), AdapterError> {
        Ok(())
    }

    /* must spawn its own process group */
    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError>;

    /* read-only; where history ends before this turn */
    fn transcript_boundary(&self, _ask: &BoundaryAsk) -> Option<u64> {
        None
    }

    /* read-only: never starts a turn */
    fn reconcile(
        &self,
        _request: ReconcileRequest,
    ) -> Result<oneshot::Receiver<Reconciled>, AdapterError> {
        Ok(unsupported())
    }

    /* read-only, no prompt; cwd only for spawning */
    fn probe_models(&self, _cwd: &Path) -> ProbeReply<ProbedModels> {
        probe_answer(Err(ProbeError::Unsupported))
    }

    /* read-only, no prompt; cwd only for spawning */
    fn probe_limits(&self, _cwd: &Path) -> ProbeReply<ObservedLimits> {
        probe_answer(Err(ProbeError::Unsupported))
    }

    /* read-only, no prompt; user-invocable only */
    fn probe_commands(&self, _cwd: &Path) -> ProbeReply<Vec<AgentCommand>> {
        probe_answer(Err(ProbeError::Unsupported))
    }

    fn start_mcp_login(&self, _ask: McpLoginAsk<'_>) -> ProbeReply<String> {
        probe_answer(Err(ProbeError::Unsupported))
    }

    /* takes it now, stops it gracefully; none: fine */
    fn release_warm(&self, _conversation_id: ConversationId) -> WarmRelease {
        released()
    }

    /* chats whose parked agent is still alive */
    fn warm_chats(&self) -> Vec<ConversationId> {
        Vec::new()
    }

    /* None: unknown; git admission refuses it */
    fn warm_activity(&self, _conversation_id: ConversationId) -> Option<WarmActivity> {
        None
    }

    /* reported: during turns or by probe_limits */
    fn limits_source(&self) -> LimitsSource {
        LimitsSource::Unsupported
    }

    /* once at start; notes from outside turns */
    fn attach_notes(&self, _notes: AdapterNotes) {}

    /* agents that push nothing are asked; never starts a turn */
    fn poll_background(&self) -> BackgroundPoll {
        polled()
    }

    /* the chat stopped; no more pulls for it */
    fn forget_background(&self, _conversation_id: ConversationId) {}

    /* read-only; checked at rewind time */
    fn resolve_cut(&self, _query: CutQuery) -> Result<CutPoint, CutError> {
        Err(CutError::Unsupported)
    }

    /* read-only; the kept point is inclusive */
    fn resolve_tail(&self, _query: TailQuery) -> Result<String, CutError> {
        Err(CutError::Unsupported)
    }

    /* the agent's own session files; None: cannot list */
    fn sessions(&self) -> Option<&dyn SessionStore> {
        None
    }
}
