use tokio::sync::{mpsc, oneshot, watch};

pub use crate::adapter_probe::{ProbeError, ProbeReply, probe_answer};
use crate::agent_commands::AgentCommand;
use crate::agent_controls::TurnControls;
use crate::chat_settings::Subagents;
use crate::context_window::{Compaction, ContextFill, is_compact_command};
use std::path::Path;

use crate::ids::{CommandId, ConversationId, NativeSessionId, RunId};
use crate::model_list::ProbedModels;
use crate::project::ReferenceDir;
use crate::question::{AgentQuestion, AnswerItem};
use crate::reconcile::{ReconcileRequest, Reconciled, unsupported};
use crate::run_end::{EndReason, RunNotice};
use crate::session_store::SessionStore;
pub use crate::turn_input::{SteerInput, TurnImage};
use crate::usage::Usage;
use crate::usage_limits::{LimitsSource, ObservedLimits};
use crate::warm::{WarmActivity, WarmRelease, released};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub steer: bool,
    pub interrupt: bool,
    pub model_in_place: bool,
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

#[derive(Debug, Clone, PartialEq)]
pub enum AdapterEvent {
    SessionStarted {
        native_session_id: NativeSessionId,
        model: String,
    },
    TextDelta(String),
    ReasoningDelta(String),
    ToolCall {
        tool_id: String,
        name: String,
        input: String,
    },
    ToolResult {
        tool_id: String,
        is_error: bool,
        output: String,
    },
    Usage(Usage),
    /* fill after the turn's last model call */
    Context(ContextFill),
    Compacted(Compaction),
    LimitsObserved(ObservedLimits),
    ApprovalRequested {
        native_id: String,
        tool_name: String,
        summary: String,
    },
    QuestionAsked {
        native_id: String,
        questions: Vec<AgentQuestion>,
    },
    /* the agent took this steer into the turn */
    SteerDelivered {
        command_id: CommandId,
    },
    /* sent just before a Completed end */
    Parked,
    /* shown in the chat as its own line */
    Notice(RunNotice),
    /* sent just before its Failed or Interrupted end */
    EndReason(EndReason),
    Ended {
        status: TurnEndStatus,
        error: Option<String>,
    },
}

/* skipped: decline it the agent's own way */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionAnswer {
    pub native_id: String,
    pub answers: Vec<AnswerItem>,
    pub skipped: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalDecision {
    pub native_id: String,
    pub allow: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum AdapterError {
    #[error("agent binary not found: {0}")]
    BinaryNotFound(String),
    #[error("failed to spawn agent: {0}")]
    Spawn(String),
    #[error("invalid turn request: {0}")]
    InvalidRequest(String),
}

pub struct TurnHandle {
    pub events: mpsc::Receiver<AdapterEvent>,
    pub interrupt: watch::Sender<bool>,
    pub decisions: mpsc::Sender<ApprovalDecision>,
    pub answers: mpsc::Sender<QuestionAnswer>,
    /* undelivered at end: the server requeues them */
    pub steers: mpsc::Sender<SteerInput>,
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

    /* must spawn its own process group */
    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError>;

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

    /* takes it now, stops it gracefully; none: fine */
    fn release_warm(&self, _conversation_id: ConversationId) -> WarmRelease {
        released()
    }

    /* chats whose parked agent is still alive */
    fn warm_chats(&self) -> Vec<ConversationId> {
        Vec::new()
    }

    /* None: unknown, so idle since parking */
    fn warm_activity(&self, _conversation_id: ConversationId) -> Option<WarmActivity> {
        None
    }

    /* reported: during turns or by probe_limits */
    fn limits_source(&self) -> LimitsSource {
        LimitsSource::Unsupported
    }

    /* the agent's own session files; None: cannot list */
    fn sessions(&self) -> Option<&dyn SessionStore> {
        None
    }
}
