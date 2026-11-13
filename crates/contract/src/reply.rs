use serde::{Deserialize, Serialize};

use crate::acp_agent::AcpAgentInfo;
use crate::command::{CommandStatus, Receipt};
use crate::harness::Harness;
use crate::ids::{EnvironmentId, JournalGeneration, Seq};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptedReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub receipt: Receipt,
    pub status: CommandStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    Invalid,
    Unauthorized,
    NotFound,
    CommandIdConflict,
    ConversationIdConflict,
    EnvironmentMismatch,
    RunMismatch,
    ApprovalResolved,
    QuestionAnswered,
    Unsupported,
    RateLimited,
    PersistenceFailed,
    PathOutsideHome,
    PathNotFound,
    PathExists,
    NotAGitRepo,
    ProjectIdConflict,
    ProjectExists,
    ProjectNotEmpty,
    RunActive,
    NoChanges,
    PushRejected,
    GhMissing,
    GhLoggedOut,
    GitFailed,
    GitTimeout,
    GitAuthFailed,
    HookFailed,
    GitIdentityMissing,
    DetachedHead,
    BehindUpstream,
    ConfirmRequired,
    GitBusy,
    SettingsConflict,
    PeerUnreachable,
    PeerRejected,
    PeerNoReply,
    CheckpointUnavailable,
    /* the chat changed since the client looked */
    RewindStale,
    PrNotFound,
    PrHeadMoved,
    /* reset_at says when the limit lifts */
    GhRateLimited,
    /* unknown outcome; read the PR first */
    GhTimeout,
    FileConflict,
    GroupIdConflict,
    /* the device or bind mode forbids terminals */
    TerminalOff,
    TerminalLimit,
    /* gateway is off under a public bind */
    PreviewOff,
    PreviewLimit,
    SwitchRunning,
    SwitchStale,
    HandoffTooLong,
    /* active chats still use the account */
    AccountInUse,
    AccountExists,
    /* sends wait while moving, stop once moved */
    ChatMoving,
    MoveRefused,
    TransferIdConflict,
    /* route only the hub may call */
    HubOnly,
    /* only an owner device may change devices */
    OwnerOnly,
    /* every device change keeps one owner */
    LastOwner,
    /* over the cap, not the wrong type */
    FileTooLarge,
    /* the phone stopped this clone */
    CloneCancelled,
    /* the server host must run gh auth login */
    CloneAuthNeeded,
}

impl ErrorCode {
    pub fn http_status(self) -> u16 {
        match self {
            Self::Invalid => 400,
            Self::Unauthorized => 401,
            Self::PathOutsideHome
            | Self::TerminalOff
            | Self::PreviewOff
            | Self::HubOnly
            | Self::OwnerOnly => 403,
            Self::NotFound | Self::PathNotFound | Self::PrNotFound => 404,
            Self::CommandIdConflict
            | Self::ConversationIdConflict
            | Self::EnvironmentMismatch
            | Self::RunMismatch
            | Self::ApprovalResolved
            | Self::QuestionAnswered
            | Self::PathExists
            | Self::ProjectIdConflict
            | Self::ProjectExists
            | Self::ProjectNotEmpty
            | Self::RunActive
            | Self::NoChanges
            | Self::PushRejected
            | Self::DetachedHead
            | Self::BehindUpstream
            | Self::ConfirmRequired
            | Self::GitBusy
            | Self::SettingsConflict
            | Self::CheckpointUnavailable
            | Self::RewindStale
            | Self::PrHeadMoved
            | Self::FileConflict
            | Self::GroupIdConflict
            | Self::TerminalLimit
            | Self::PreviewLimit
            | Self::SwitchRunning
            | Self::SwitchStale
            | Self::AccountInUse
            | Self::AccountExists
            | Self::ChatMoving
            | Self::TransferIdConflict
            | Self::LastOwner
            | Self::CloneCancelled => 409,
            Self::Unsupported
            | Self::NotAGitRepo
            | Self::GhMissing
            | Self::GhLoggedOut
            | Self::HookFailed
            | Self::GitIdentityMissing
            | Self::CloneAuthNeeded
            | Self::HandoffTooLong
            | Self::FileTooLarge
            | Self::MoveRefused => 422,
            Self::RateLimited | Self::GhRateLimited => 429,
            Self::GitFailed | Self::GitAuthFailed | Self::PeerRejected => 502,
            Self::PersistenceFailed | Self::PeerUnreachable => 503,
            /* unknown outcome; publish converges on retry */
            Self::GitTimeout | Self::GhTimeout | Self::PeerNoReply => 504,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorReply {
    pub environment_id: Option<EnvironmentId>,
    pub error: ErrorCode,
    pub message: String,
    /* redacted tail of hook or git output */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /* gh_rate_limited only */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvironmentInfo {
    pub environment_id: EnvironmentId,
    pub journal_generation: JournalGeneration,
    pub seq: Seq,
    pub harnesses: Vec<Harness>,
    /* harnesses whose agent can steer a live turn */
    #[serde(default)]
    pub steer_harnesses: Vec<Harness>,
    /* keep references read-only; absent: older server */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_harnesses: Option<Vec<Harness>>,
    /* configured ACP agents; absent: none */
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acp_agents: Vec<AcpAgentInfo>,
    /* the machine's display name; absent: unknown */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine_name: Option<String>,
    /* the server's home folder; absent: unknown */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_dir: Option<String>,
}
