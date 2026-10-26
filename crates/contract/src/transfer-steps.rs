use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentId;
use crate::agent_cli::AgentCliStatus;
use crate::agent_controls::{PermissionMode, PlanMode};
use crate::chat_settings::Subagents;
use crate::harness::Harness;
use crate::ids::{ConversationId, EnvironmentId, ProjectId};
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
/* a manifest or a page of blocks; one oversized block still fits */
pub const TRANSFER_JSON_BYTES: usize = 16 * 1024 * 1024;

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
