use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::command::CommandStatus;
use crate::chat_settings::Subagents;
use crate::event::{ApprovalStatus, ResolveAction};
use crate::harness::Harness;
use crate::ids::{ApprovalId, CommandId, ConversationId, EnvironmentId, ProjectId, WorktreeId};
use crate::worktree::WorktreeRemoval;
use crate::worktree_base::BaseFetch;

/* worktree needs a project; absent means in_folder */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationMode {
    InFolder,
    Worktree,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateConversation {
    pub conversation_id: ConversationId,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub harness: Option<Harness>,
    /* acp only: which configured agent */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    #[serde(default)]
    pub project_id: Option<ProjectId>,
    #[serde(default)]
    pub mode: Option<ConversationMode>,
    /* absent: the harness default */
    #[serde(default)]
    pub subagents: Option<Subagents>,
    /* branch or commit; absent uses checked-out head */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /* worktree mode: continue in this idle worktree instead */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reuse_worktree: Option<WorktreeId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationCreatedReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub conversation_id: ConversationId,
    pub title: String,
    pub cwd: String,
    pub default_model: String,
    pub harness: Harness,
    pub project_id: Option<ProjectId>,
    pub worktree_id: Option<WorktreeId>,
    pub subagents: Subagents,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acp_agent: Option<AcpAgentId>,
    /* only new worktrees fetch; replays never repeat */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_fetch: Option<BaseFetch>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenameConversation {
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationRenamedReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub conversation_id: ConversationId,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolveCommand {
    pub action: ResolveAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OkReply {
    pub environment_id: EnvironmentId,
}

/* abandoned: later submits of that id are refused for good */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum AbandonReply {
    Abandoned,
    Exists { status: CommandStatus },
}

/* command_id is the new command; the same id on every repeat */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendAgainReply {
    pub command_id: CommandId,
    pub environment_id: EnvironmentId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalDecisionBody {
    pub decision: Decision,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalReply {
    pub environment_id: EnvironmentId,
    pub approval_id: ApprovalId,
    pub status: ApprovalStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveConversation {
    #[serde(default)]
    pub remove_worktree: bool,
}

/* worktree: null unless removal was asked */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub conversation_id: ConversationId,
    pub archived: bool,
    pub worktree: Option<WorktreeRemoval>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TitleSource {
    Auto,
    User,
}
