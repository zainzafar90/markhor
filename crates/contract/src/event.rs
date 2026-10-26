use serde::{Deserialize, Serialize};

use crate::agent_controls::{PermissionMode, PlanMode};
use crate::chat_settings::Subagents;
use crate::context_window::{Compacted, ContextFill};
pub use crate::event_envelope::EventEnvelope;
pub use crate::event_status::{AcceptedCommand, ApprovalStatus, RunEndStatus};
use crate::event_tool::{ToolCallFacts, ToolResultFacts};
use crate::git_action::GitProgress;
use crate::handoff::{AgentSwitched, Handoff};
use crate::ids::{ApprovalId, BlockId, NativeSessionId, ProjectId, QuestionId, WorktreeId};
use crate::project::ProjectFacts;
use crate::pull_request_facts::PrUpdated;
use crate::question::{AgentQuestion, AnswerItem, QuestionStatus};
use crate::queue_edit::QueueMove;
pub use crate::queue_edit::ResolveAction;
use crate::reconcile::ReconcileOutcome;
pub use crate::resync::ResyncRequired;
use crate::rewind::{Forked, Rewound};
use crate::run_end::{EndReason, NoticeKind};
use crate::session_import::{ImportedBlock, SessionImported};
use crate::todo_list::TodoSnapshot;
use crate::transfer_steps::{MovedBlocks, MovedIn, MovedOut};
use crate::usage::Usage;
use crate::usage_limits::UsageLimits;
use crate::worktree::{WorktreeFacts, WorktreeState};
pub use crate::write::TitleSource;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Event {
    #[serde(rename = "conversation.created")]
    ConversationCreated {
        title: String,
        default_model: String,
        cwd: String,
        harness: crate::harness::Harness,
        /* absent in events journaled before v8 */
        #[serde(default)]
        project_id: Option<ProjectId>,
        subagents: Subagents,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        acp_agent: Option<crate::acp_agent::AcpAgentId>,
    },
    #[serde(rename = "conversation.titled")]
    ConversationTitled { title: String, source: TitleSource },
    #[serde(rename = "conversation.settings_changed")]
    ConversationSettingsChanged {
        subagents: Subagents,
        default_model: String,
        permission_mode: PermissionMode,
        plan: PlanMode,
        effort: String,
    },
    #[serde(rename = "command.accepted")]
    CommandAccepted(AcceptedCommand),
    #[serde(rename = "command.resolved")]
    CommandResolved { action: ResolveAction },
    /* a steer that missed its run, now queued */
    #[serde(rename = "command.requeued")]
    CommandRequeued { queue_position: u64 },
    /* run_id is the run it now steers */
    #[serde(rename = "command.promoted")]
    CommandPromoted {},
    #[serde(rename = "command.edited")]
    CommandEdited { text: String },
    #[serde(rename = "queue.reordered")]
    QueueReordered { moves: Vec<QueueMove> },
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
    RunToolCall(ToolCallFacts),
    #[serde(rename = "run.tool_result")]
    RunToolResult(ToolResultFacts),
    #[serde(rename = "run.usage")]
    RunUsage(Usage),
    #[serde(rename = "run.context")]
    RunContext(ContextFill),
    #[serde(rename = "run.compacted")]
    RunCompacted(Compacted),
    #[serde(rename = "run.ended")]
    RunEnded {
        status: RunEndStatus,
        error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<EndReason>,
    },
    #[serde(rename = "run.notice")]
    RunNotice {
        block_id: BlockId,
        kind: NoticeKind,
        text: String,
    },
    /* command_id is the steer, run_id its run */
    #[serde(rename = "run.steer_delivered")]
    RunSteerDelivered {},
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
    #[serde(rename = "conversation.archived")]
    ConversationArchived {},
    #[serde(rename = "conversation.unarchived")]
    ConversationUnarchived {},
    #[serde(rename = "conversation.marked")]
    ConversationMarked(crate::conversation_marks::ConversationMarks),
    #[serde(rename = "message.bookmarked")]
    MessageBookmarked { block_id: BlockId, bookmarked: bool },
    #[serde(rename = "conversation.rewound")]
    ConversationRewound(Rewound),
    #[serde(rename = "conversation.rewind_undone")]
    ConversationRewindUndone { rewind_id: uuid::Uuid },
    #[serde(rename = "conversation.forked")]
    ConversationForked(Forked),
    /* the agent's id for the run's turn, for a later cut */
    #[serde(rename = "run.native_turn")]
    RunNativeTurn { turn_ref: String },
    #[serde(rename = "conversation.imported")]
    ConversationImported(SessionImported),
    /* a parked agent's own turn, its own block */
    #[serde(rename = "conversation.parked_reply")]
    ConversationParkedReply { block_id: BlockId, text: String },
    #[serde(rename = "conversation.message_imported")]
    ConversationMessageImported(ImportedBlock),
    #[serde(rename = "run.todos")]
    RunTodos(TodoSnapshot),
    #[serde(rename = "project.created")]
    ProjectCreated(ProjectFacts),
    #[serde(rename = "project.updated")]
    ProjectUpdated(ProjectFacts),
    #[serde(rename = "project.removed")]
    ProjectRemoved { project_id: ProjectId },
    #[serde(rename = "worktree.created")]
    WorktreeCreated(WorktreeFacts),
    #[serde(rename = "worktree.state_changed")]
    WorktreeStateChanged {
        worktree_id: WorktreeId,
        state: WorktreeState,
    },
    #[serde(rename = "usage.limits_observed")]
    UsageLimitsObserved(UsageLimits),
    #[serde(rename = "checkpoint.captured")]
    CheckpointCaptured(crate::checkpoint::CheckpointFacts),
    #[serde(rename = "git.progress")]
    GitProgress(GitProgress),
    #[serde(rename = "pr.updated")]
    PrUpdated(PrUpdated),
    /* conversation_id names the saving chat */
    #[serde(rename = "file.saved")]
    FileSaved(crate::file_write::FileSaved),
    /* conversation_id names the calling chat */
    #[serde(rename = "mcp.tool_called")]
    McpToolCalled(crate::agent_mcp::McpToolCall),
    #[serde(rename = "conversation.agent_switched")]
    ConversationAgentSwitched(AgentSwitched),
    #[serde(rename = "run.handoff")]
    RunHandoff(Handoff),
    /* the target of a move, once committed */
    #[serde(rename = "conversation.moved_in")]
    ConversationMovedIn(MovedIn),
    #[serde(rename = "conversation.blocks_moved")]
    ConversationBlocksMoved(MovedBlocks),
    /* the source of a move, archived with a link forward */
    #[serde(rename = "conversation.moved_out")]
    ConversationMovedOut(MovedOut),
    #[serde(rename = "worktree.published")]
    WorktreePublished {
        worktree_id: WorktreeId,
        commit: String,
        pr_url: Option<String>,
        pr_number: Option<u64>,
    },
}
