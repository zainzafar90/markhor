use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::agent_controls::{PermissionMode, PlanMode};
use crate::attachment::AttachmentRef;
use crate::command::CommandStatus;
use crate::event::{ApprovalStatus, RunEndStatus};
use crate::harness::Harness;
use crate::ids::{
    ApprovalId, BlobId, BlockId, CommandId, ConversationId, EnvironmentId, JournalGeneration,
    QuestionId, RunId, Seq,
};
use crate::question::{AgentQuestion, AnswerItem, QuestionStatus};
use crate::reconcile::RecoveryNote;
use crate::run_end::EndReason;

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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveRun {
    pub run_id: RunId,
    pub started_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub block_id: BlockId,
    pub ordinal: u64,
    pub command_id: Option<CommandId>,
    pub run_id: Option<RunId>,
    /* the rewind that folded it away; Show reads it */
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
    },
    RunStatus {
        status: RunEndStatus,
        error: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<EndReason>,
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
}

fn is_false(value: &bool) -> bool {
    !*value
}

pub fn user_block_id(command_id: CommandId) -> BlockId {
    BlockId(format!("cmd:{command_id}"))
}

pub fn text_block_id(run_id: RunId, index: u32) -> BlockId {
    BlockId(format!("txt:{run_id}:{index}"))
}

pub fn recovered_text_block_id(run_id: RunId) -> BlockId {
    BlockId(format!("txt:{run_id}:recovered"))
}

pub fn reasoning_block_id(run_id: RunId, index: u32) -> BlockId {
    BlockId(format!("rsn:{run_id}:{index}"))
}

pub fn tool_block_id(run_id: RunId, tool_id: &str) -> BlockId {
    BlockId(format!("tool:{run_id}:{tool_id}"))
}

pub fn question_block_id(question_id: QuestionId) -> BlockId {
    BlockId(format!("qst:{question_id}"))
}

pub fn approval_block_id(approval_id: ApprovalId) -> BlockId {
    BlockId(format!("apr:{approval_id}"))
}

pub fn compaction_block_id(run_id: RunId, index: u32) -> BlockId {
    BlockId(format!("cmp:{run_id}:{index}"))
}

pub fn run_status_block_id(run_id: RunId) -> BlockId {
    BlockId(format!("run:{run_id}"))
}

pub fn notice_block_id(run_id: RunId, index: u32) -> BlockId {
    BlockId(format!("ntc:{run_id}:{index}"))
}

/* seq of the event that wrote it */
pub fn parked_reply_block_id(conversation_id: ConversationId, seq: Seq) -> BlockId {
    BlockId(format!("wake:{conversation_id}:{seq}"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationSummary {
    pub conversation_id: crate::ids::ConversationId,
    pub title: String,
    pub status: ConversationStatus,
    pub last_activity_at: String,
    pub queue_paused_reason: Option<String>,
    pub harness: Harness,
    /* "default": the agent's own default */
    pub default_model: String,
    /* seq of the last settings change; 0: never */
    pub settings_revision: u64,
    pub permission_mode: PermissionMode,
    pub plan: PlanMode,
    /* "default": the agent's own default */
    pub effort: String,
    pub attention: Option<AttentionKind>,
    pub project_id: Option<crate::ids::ProjectId>,
    pub worktree_id: Option<crate::ids::WorktreeId>,
    pub archived: bool,
    /* seq of the last finished or needs-you output; 0: none */
    pub output_seq: u64,
    pub marks: crate::conversation_marks::ConversationMarks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttentionKind {
    Approval,
    Question,
    Recovery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationStatus {
    Idle,
    Queued,
    Running,
    Paused,
    NeedsAttention,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationList {
    pub environment_id: EnvironmentId,
    pub conversations: Vec<ConversationSummary>,
}
