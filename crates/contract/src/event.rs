use serde::{Deserialize, Serialize};

use crate::command::Receipt;
use crate::harness::Harness;
use crate::ids::{
    ApprovalId, BlobId, BlockId, CommandId, ConversationId, EnvironmentId, JournalGeneration,
    NativeSessionId, QuestionId, RunId, Seq,
};
use crate::question::{AgentQuestion, AnswerItem, QuestionStatus};
use crate::reconcile::ReconcileOutcome;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub environment_id: EnvironmentId,
    pub journal_generation: JournalGeneration,
    pub seq: Seq,
    pub conversation_id: ConversationId,
    pub run_id: Option<RunId>,
    pub command_id: Option<CommandId>,
    pub at: String,
    #[serde(flatten)]
    pub event: Event,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Event {
    #[serde(rename = "conversation.created")]
    ConversationCreated {
        title: String,
        default_model: String,
        cwd: String,
        harness: Harness,
    },
    #[serde(rename = "conversation.titled")]
    ConversationTitled { title: String, source: TitleSource },
    #[serde(rename = "command.accepted")]
    CommandAccepted(AcceptedCommand),
    #[serde(rename = "command.resolved")]
    CommandResolved { action: ResolveAction },
    #[serde(rename = "queue.paused")]
    QueuePaused { reason: String },
    #[serde(rename = "queue.resumed")]
    QueueResumed { reason: String },
    #[serde(rename = "run.started")]
    RunStarted {
        native_session_id: NativeSessionId,
        model: String,
    },
    #[serde(rename = "run.text")]
    RunText { block_id: BlockId, text: String },
    #[serde(rename = "run.reasoning")]
    RunReasoning { block_id: BlockId, text: String },
    #[serde(rename = "run.tool_call")]
    RunToolCall {
        tool_id: String,
        name: String,
        input_preview: String,
        input_blob_id: Option<BlobId>,
    },
    #[serde(rename = "run.tool_result")]
    RunToolResult {
        tool_id: String,
        is_error: bool,
        output_preview: String,
        blob_id: Option<BlobId>,
    },
    #[serde(rename = "run.usage")]
    RunUsage(Usage),
    #[serde(rename = "run.ended")]
    RunEnded {
        status: RunEndStatus,
        error: Option<String>,
    },
    #[serde(rename = "run.dispatch_unknown")]
    RunDispatchUnknown { reason: String },
    #[serde(rename = "run.approval_requested")]
    RunApprovalRequested {
        approval_id: ApprovalId,
        tool_name: String,
        summary: String,
    },
    #[serde(rename = "run.approval_resolved")]
    RunApprovalResolved {
        approval_id: ApprovalId,
        status: ApprovalStatus,
    },
    #[serde(rename = "run.question_asked")]
    RunQuestionAsked {
        question_id: QuestionId,
        questions: Vec<AgentQuestion>,
    },
    #[serde(rename = "run.question_answered")]
    RunQuestionAnswered {
        question_id: QuestionId,
        status: QuestionStatus,
        answers: Vec<AnswerItem>,
    },
    #[serde(rename = "run.reconciled")]
    RunReconciled {
        outcome: ReconcileOutcome,
        evidence: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TitleSource {
    Auto,
    User,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Allowed,
    Denied,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptedCommand {
    #[serde(flatten)]
    pub receipt: Receipt,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolveAction {
    Cancel,
    MarkDone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunEndStatus {
    Completed,
    Failed,
    Interrupted,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: Option<u64>,
    pub cache_write_tokens: Option<u64>,
}

/* sent on the stream, never journaled */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResyncRequired {
    pub environment_id: EnvironmentId,
    pub journal_generation: JournalGeneration,
    pub reason: String,
}
