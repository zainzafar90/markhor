use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::agent_cli::AgentCliStatus;
use crate::agent_controls::{PermissionMode, PlanMode};
use crate::attachment::AttachmentRef;
use crate::chat_settings::Subagents;
use crate::handoff::PendingSwitch;
use crate::harness::Harness;
use crate::ids::{ConversationId, EnvironmentId, ProjectId, TransferId};
use crate::todo_list::TodoStatus;
use crate::transfer::{MoveCounts, Refusal};

/* blocks leave and arrive in pages of this many */
pub const BLOCK_PAGE: u64 = 250;
/* a page stops early past this many bytes of text */
pub const BLOCK_PAGE_BYTES: usize = 512 * 1024;
pub const MAX_ATTACHMENT_BYTES: u64 = 200 * 1024 * 1024;
pub const MAX_PATCH_BYTES: u64 = 50 * 1024 * 1024;
pub const MAX_PATCH_FILES: u64 = 5_000;
pub const MAX_MOVED_BLOCKS: u64 = 10_000;
pub const FILE_CHUNK_BYTES: u64 = 2 * 1024 * 1024;

/* the source folder, as the target must find it */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderFacts {
    pub project_name: String,
    pub remote_url: String,
    pub branch: String,
    pub head_commit: String,
    /* where the chat's worktree branched from */
    pub base_branch: String,
    pub base_commit: String,
    pub uncommitted_files: u64,
    pub patch_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatSettings {
    pub model: String,
    pub effort: String,
    pub permission_mode: PermissionMode,
    pub plan: PlanMode,
    pub subagents: Subagents,
}

/* source plan: read only, nothing locks */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceFacts {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub title: String,
    pub harness: Harness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    pub settings: ChatSettings,
    pub moves: MoveCounts,
    /* absent: a projectless chat */
    pub folder: Option<FolderFacts>,
    pub refusals: Vec<Refusal>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetQuery {
    pub harness: Harness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    pub folder: Option<FolderFacts>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetProject {
    pub project_id: ProjectId,
    pub name: String,
}

/* target plan: matches the project, checks the branch and the agent */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetFacts {
    pub environment_id: EnvironmentId,
    pub enabled: bool,
    pub status: Option<AgentCliStatus>,
    pub project: Option<TargetProject>,
    pub refusals: Vec<Refusal>,
}

/* one attachment that travels; bytes follow in chunks */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedAttachment {
    pub reference: AttachmentRef,
    /* base64 thumbnail, as uploaded */
    pub thumbnail: Option<String>,
    /* the source command that sent it */
    pub source_command: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedQueued {
    pub command_id: String,
    pub text: String,
    pub model: Option<String>,
    pub attachments: Vec<AttachmentRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedTodo {
    pub text: String,
    pub status: TodoStatus,
}

/* snoozed; until is absent when only new output wakes the chat */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedSnooze {
    pub until: Option<String>,
}

/* source lock: the target's name rides on the lock for the chat's banner */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LockRequest {
    pub target_name: String,
}

/* source lock reply: the manifest, without blocks and bytes */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Locked {
    pub facts: SourceFacts,
    pub pinned: bool,
    pub snooze: Option<MovedSnooze>,
    /* source block ids of the bookmarked messages */
    pub bookmarks: Vec<String>,
    pub todos: Vec<MovedTodo>,
    pub queued: Vec<MovedQueued>,
    pub attachments: Vec<MovedAttachment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedBlock {
    pub source_block_id: String,
    pub kind: String,
    pub text: Option<String>,
    pub tool_id: Option<String>,
    pub name: Option<String>,
    pub input_preview: Option<String>,
    pub is_error: Option<bool>,
    pub output_preview: Option<String>,
    pub run_status: Option<String>,
    pub error: Option<String>,
    pub end_reason: Option<String>,
    pub attachments: Option<Vec<AttachmentRef>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlocksPage {
    pub blocks: Vec<MovedBlock>,
    /* pass back as `after`; absent: that was the last page */
    pub next_after: Option<u64>,
}

/* target begin: creates the worktree and a hidden inbox, safe to resend */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeginInbox {
    pub conversation_id: ConversationId,
    pub source_name: String,
    pub source_conversation_id: ConversationId,
    pub locked: Locked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InboxState {
    /* never began here */
    Absent,
    Staged,
    Applied,
    Committed,
    Aborted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboxStatus {
    pub environment_id: EnvironmentId,
    pub transfer_id: TransferId,
    pub state: InboxState,
    pub staged_blocks: u64,
    pub conversation_id: Option<ConversationId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageBlocks {
    /* position of the first block in the page, from 1 */
    pub first: u64,
    pub blocks: Vec<MovedBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommitInbox {
    pub expected_blocks: u64,
}

/* source finish: archive read-only with a link forward */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinishMove {
    pub target_name: String,
    pub target_conversation_id: ConversationId,
}

/* journaled on the target at commit */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedIn {
    pub transfer_id: TransferId,
    pub source_name: String,
    pub source_conversation_id: ConversationId,
    pub pending: PendingSwitch,
    pub blocks: u64,
}

/* journaled in pages; block ids are minted from the new chat and position */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedBlocks {
    pub first: u64,
    pub blocks: Vec<MovedBlock>,
}

/* journaled on the source when it is archived */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedOut {
    pub transfer_id: TransferId,
    pub target_name: String,
    pub target_conversation_id: ConversationId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveDirection {
    From,
    To,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveStage {
    Moving,
    Moved,
}

/* the link on a chat that is moving, moved away, or arrived by a move */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMove {
    pub transfer_id: TransferId,
    pub direction: MoveDirection,
    pub stage: MoveStage,
    pub machine: String,
    pub other_conversation_id: Option<ConversationId>,
}
