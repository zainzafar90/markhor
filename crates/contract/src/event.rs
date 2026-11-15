use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::agent_controls::{PermissionMode, PlanMode};
use crate::agent_options::AgentOptions;
use crate::chat_settings::Subagents;
use crate::context_window::{CompactTrigger, Compacted, ContextFill};
pub use crate::event_created::CreatedFacts;
pub use crate::event_envelope::EventEnvelope;
pub use crate::event_status::{AcceptedCommand, ApprovalStatus, RunEndStatus};
use crate::event_tool::{ToolCallFacts, ToolResultFacts};
use crate::git_action::GitProgress;
use crate::handoff::{AgentSwitched, Handoff};
use crate::harness::Harness;
use crate::ids::{AccountId, ApprovalId, BlockId, NativeSessionId, ProjectId, QuestionId};
use crate::mcp_server_state::McpServerState;
use crate::project::{ProjectCreated, ProjectFacts};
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
use crate::usage::Usage;
use crate::usage_limits::UsageLimits;
use crate::worktree::WorktreeFacts;
pub use crate::write::TitleSource;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Event {
    #[serde(rename = "conversation.created")]
    ConversationCreated(CreatedFacts),
    #[serde(rename = "conversation.titled")]
    ConversationTitled { title: String, source: TitleSource },
    #[serde(rename = "conversation.settings_changed")]
    ConversationSettingsChanged {
        subagents: Subagents,
        default_model: String,
        permission_mode: PermissionMode,
        plan: PlanMode,
        effort: String,
        #[serde(default, skip_serializing_if = "AgentOptions::is_default")]
        agent_options: AgentOptions,
    },
    #[serde(rename = "command.accepted")]
    CommandAccepted(AcceptedCommand),
    #[serde(rename = "command.resolved")]
    CommandResolved { action: ResolveAction },
    /* a steer that missed its run, now queued */
    #[serde(rename = "command.requeued")]
    CommandRequeued {
        queue_position: u64,
        /* set when the agent refused the steer */
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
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
        /* absent on events journaled before it was added */
        #[serde(default, skip_serializing_if = "Option::is_none")]
        harness: Option<Harness>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        acp_agent: Option<AcpAgentId>,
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
    /* ends at run.compacted, run.ended or a failed notice */
    #[serde(rename = "run.compacting")]
    RunCompacting { trigger: CompactTrigger },
    #[serde(rename = "run.compacted")]
    RunCompacted(Compacted),
    #[serde(rename = "run.mcp_server")]
    RunMcpServer(McpServerState),
    #[serde(rename = "run.ended")]
    RunEnded {
        status: RunEndStatus,
        error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<EndReason>,
        /* none: the Default account */
        #[serde(default, skip_serializing_if = "Option::is_none")]
        account: Option<AccountId>,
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
        #[serde(default)]
        can_allow_session: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        origin: Option<String>,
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
    /* boot undid the files; chat not rewound */
    #[serde(rename = "conversation.rewind_interrupted")]
    ConversationRewindInterrupted { restore_id: uuid::Uuid },
    #[serde(rename = "conversation.forked")]
    ConversationForked(Forked),
    /* agent's turn id, kept for later cuts */
    #[serde(rename = "run.native_turn")]
    RunNativeTurn { turn_ref: String },
    #[serde(rename = "conversation.imported")]
    ConversationImported(SessionImported),
    /* a parked agent's own turn, its own block */
    #[serde(rename = "conversation.parked_reply")]
    ConversationParkedReply { block_id: BlockId, text: String },
    /* a parked agent's tool call, a notice */
    #[serde(rename = "conversation.parked_tool")]
    ConversationParkedTool { block_id: BlockId, text: String },
    #[serde(rename = "conversation.message_imported")]
    ConversationMessageImported(ImportedBlock),
    #[serde(rename = "run.todos")]
    RunTodos(TodoSnapshot),
    #[serde(rename = "project.created")]
    ProjectCreated(ProjectCreated),
    #[serde(rename = "project.updated")]
    ProjectUpdated(ProjectFacts),
    #[serde(rename = "project.removed")]
    ProjectRemoved { project_id: ProjectId },
    #[serde(rename = "worktree.created")]
    WorktreeCreated(WorktreeFacts),
    #[serde(rename = "worktree.state_changed")]
    WorktreeStateChanged(crate::worktree::WorktreeStateChange),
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
    /* null conversation_id: the switch belongs to the project */
    #[serde(rename = "project.agent_tools_changed")]
    ProjectAgentToolsChanged(crate::agent_mcp::ProjectAgentToolsChanged),
    #[serde(rename = "conversation.agent_switched")]
    ConversationAgentSwitched(AgentSwitched),
    #[serde(rename = "run.handoff")]
    RunHandoff(Handoff),
    #[serde(rename = "conversation.moved_in")]
    ConversationMovedIn(crate::transfer_link::MovedIn),
    #[serde(rename = "conversation.blocks_moved")]
    ConversationBlocksMoved(crate::transfer_link::MovedBlocks),
    #[serde(rename = "conversation.moved_out")]
    ConversationMovedOut(crate::transfer_link::MovedOut),
    #[serde(rename = "worktree.published")]
    WorktreePublished(crate::worktree::WorktreePublished),
    #[serde(rename = "conversation.folder_changed")]
    ConversationFolderChanged(crate::worktree_edit::FolderChanged),
    /* a task or run changed; clients refetch */
    #[serde(rename = "schedule.changed")]
    ScheduleChanged {},
    /* the chat agent's command list moved; clients refetch */
    #[serde(rename = "run.commands_changed")]
    RunCommandsChanged {},
    /* background sign-in probes finished; clients refetch */
    #[serde(rename = "accounts.changed")]
    AccountsChanged {},
}
