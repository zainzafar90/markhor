use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::agent_controls::{PermissionMode, PlanMode};
use crate::agent_options::AgentOptions;
use crate::attachment::AttachmentRef;
use crate::command::CommandStatus;
use crate::event::{ApprovalStatus, RunEndStatus};
use crate::handoff::{HandoffFacts, PendingSwitch};
use crate::harness::Harness;
use crate::ids::{
    ApprovalId, BlobId, BlockId, CommandId, ConversationId, EnvironmentId, JournalGeneration,
    QuestionId, RunId, Seq,
};
use crate::question::{AgentQuestion, AnswerItem, QuestionStatus};
use crate::reconcile::RecoveryNote;
use crate::run_end::EndReason;
use crate::tool_facts::ToolFacts;

pub use crate::block_ids::*;
pub use crate::conversation_status::{AttentionKind, ConversationStatus};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockPage {
    pub environment_id: EnvironmentId,
    pub journal_generation: JournalGeneration,
    pub seq: Seq,
    pub blocks: Vec<Block>,
    pub next_before: Option<u64>,
    /* newest page only; absent when nothing is running */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_run: Option<ActiveRun>,
    /* newest page only; why queued sends wait */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue_skip: Option<crate::queue_skip::QueueSkipReason>,
    /* newest page only; absent: born in Markhor */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub import: Option<crate::session_import::ImportInfo>,
    /* newest page only; marks chat open */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub todos: Option<crate::todo_list::TodoListReply>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveRun {
    pub run_id: RunId,
    pub started_at: String,
    /* prompt block is cmd:<id>; older servers omit it */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command_id: Option<CommandId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub block_id: BlockId,
    pub ordinal: u64,
    pub command_id: Option<CommandId>,
    pub run_id: Option<RunId>,
    /* the rewind that folded it away */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rewound: Option<Uuid>,
    #[serde(flatten)]
    pub kind: BlockKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlockKind {
    UserText {
        text: String,
        status: CommandStatus,
        recovery: Option<RecoveryNote>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attachments: Vec<AttachmentRef>,
        /* absent for imported messages, which have no receipt */
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sent_at: Option<String>,
        #[serde(default, skip_serializing_if = "is_false")]
        bookmarked: bool,
        /* absent until a run started it */
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ran_by: Option<crate::block_ran_by::RanBy>,
    },
    AssistantText {
        text: String,
    },
    Reasoning {
        text: String,
    },
    Tool {
        tool_id: String,
        name: String,
        input_preview: String,
        input_blob_id: Option<BlobId>,
        is_error: Option<bool>,
        output_preview: Option<String>,
        blob_id: Option<BlobId>,
        #[serde(default, skip_serializing_if = "ToolFacts::is_default")]
        facts: ToolFacts,
    },
    RunStatus {
        status: RunEndStatus,
        error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<EndReason>,
        /* none: the Default account */
        #[serde(default, skip_serializing_if = "Option::is_none")]
        account: Option<crate::ids::AccountId>,
        /* when the run started, from the journal */
        #[serde(default, skip_serializing_if = "Option::is_none")]
        started_at: Option<String>,
        /* when the run ended, from the journal */
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ended_at: Option<String>,
    },
    Notice {
        text: String,
    },
    Question {
        question_id: QuestionId,
        questions: Vec<AgentQuestion>,
        status: QuestionStatus,
        answers: Vec<AnswerItem>,
    },
    Approval {
        approval_id: ApprovalId,
        tool_name: String,
        summary: String,
        status: ApprovalStatus,
        #[serde(default)]
        can_allow_session: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        origin: Option<String>,
    },
    Compaction {
        before_tokens: Option<u64>,
        after_tokens: Option<u64>,
    },
    /* a fork's copied history ends here */
    ForkSeam {
        source_conversation_id: ConversationId,
        source_title: String,
    },
    AgentSwitch {
        #[serde(flatten)]
        facts: HandoffFacts,
    },
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationSummary {
    pub conversation_id: crate::ids::ConversationId,
    pub title: String,
    pub status: ConversationStatus,
    pub last_activity_at: String,
    pub queue_paused_reason: Option<String>,
    pub harness: Harness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<crate::acp_agent::AcpAgentId>,
    /* none: the Default account */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<crate::ids::AccountId>,
    /* "default": the agent's own default */
    pub default_model: String,
    /* seq of the last settings change; 0: never */
    pub settings_revision: u64,
    pub permission_mode: PermissionMode,
    pub plan: PlanMode,
    /* "default": the agent's own default */
    pub effort: String,
    #[serde(default, skip_serializing_if = "AgentOptions::is_default")]
    pub agent_options: AgentOptions,
    pub attention: Option<AttentionKind>,
    pub project_id: Option<crate::ids::ProjectId>,
    pub worktree_id: Option<crate::ids::WorktreeId>,
    pub archived: bool,
    /* last finished or needs-you seq; 0: none */
    pub output_seq: u64,
    pub marks: crate::conversation_marks::ConversationMarks,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_switch: Option<PendingSwitch>,
    /* absent: a person started it */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_by: Option<crate::ids::ConversationId>,
    /* set while moving, moved away, or arrived */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_move: Option<crate::transfer_link::ChatMove>,
    /* absent: no run has ended */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_run_outcome: Option<crate::conversation_outcome::LastRunOutcome>,
    /* set while attention is an approval or question */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_ask: Option<crate::conversation_outcome::PendingAsk>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationList {
    pub environment_id: EnvironmentId,
    pub conversations: Vec<ConversationSummary>,
}
