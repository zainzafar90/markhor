use serde::{Deserialize, Serialize};

use crate::agent_cli::AgentCliStatus;
use crate::agent_controls::PermissionMode;
use crate::harness::Harness;
use crate::ids::{AccountId, ConversationId, EnvironmentId, TransferId};

/* local is the hub itself */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Machine {
    Local,
    Peer { peer_id: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferState {
    Preflight,
    Locked,
    Copied,
    Committed,
    Failed,
    /* timed out; the hub asks target before retrying */
    Unknown,
}

impl TransferState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Preflight => "preflight",
            Self::Locked => "locked",
            Self::Copied => "copied",
            Self::Committed => "committed",
            Self::Failed => "failed",
            Self::Unknown => "unknown",
        }
    }

    pub fn is_settled(self) -> bool {
        matches!(self, Self::Committed | Self::Failed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewTransfer {
    pub conversation_id: ConversationId,
    pub source: Machine,
    pub target: Machine,
    /* the target's account; absent: its Default */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_account: Option<AccountId>,
}

/* the transfer id is the request key */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartTransfer {
    pub transfer_id: TransferId,
    pub conversation_id: ConversationId,
    pub source: Machine,
    pub target: Machine,
    /* the target's account; absent: its Default */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_account: Option<AccountId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusalReason {
    SameMachine,
    RunActive,
    AlreadyMoving,
    AgentOff,
    AgentSignedOut,
    AccountMissing,
    AgentTooOld,
    AgentMissing,
    AttachmentsTooBig,
    ChatTooLong,
    PatchTooBig,
    NoRemote,
    DetachedHead,
    ProjectMissing,
    BranchNotOnRemote,
    BranchNotPushed,
    RemoteUnreachable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    pub reason: RefusalReason,
    pub message: String,
}

/* what travels; the rest stays on the source */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveCounts {
    pub blocks: u64,
    pub turns: u64,
    pub bookmarks: u64,
    pub queued: u64,
    pub attachments: u64,
    pub attachment_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum FolderPlan {
    /* projectless: the conversation only */
    None,
    Matched {
        project_name: String,
        branch: String,
        uncommitted_files: u64,
        patch_bytes: u64,
    },
    Missing {
        remote_url: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetAgent {
    pub enabled: bool,
    /* absent: the agent has no managed CLI */
    pub status: Option<AgentCliStatus>,
}

/* ids are the target machine's own */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetAccount {
    pub account_id: AccountId,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferPreview {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub title: String,
    pub source_name: String,
    pub target_name: String,
    pub harness: Harness,
    pub model: String,
    /* carries over as is, Full access included */
    pub permission_mode: PermissionMode,
    pub moves: MoveCounts,
    pub folder: FolderPlan,
    pub target_agent: TargetAgent,
    /* the target's accounts for this agent, besides Default */
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_accounts: Vec<TargetAccount>,
    /* empty: the move may start */
    pub refusals: Vec<Refusal>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferView {
    pub environment_id: EnvironmentId,
    pub transfer_id: TransferId,
    pub conversation_id: ConversationId,
    /* appears on target at committed */
    pub target_conversation_id: ConversationId,
    pub source: Machine,
    pub target: Machine,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_account: Option<AccountId>,
    pub state: TransferState,
    /* failed and unknown only */
    pub reason: Option<String>,
    pub replayed: bool,
    pub updated_at: String,
}
