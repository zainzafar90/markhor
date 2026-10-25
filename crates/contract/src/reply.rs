use serde::{Deserialize, Serialize};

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
    SettingsConflict,
    PeerUnreachable,
    PeerRejected,
    PeerNoReply,
    CheckpointUnavailable,
}

impl ErrorCode {
    pub fn http_status(self) -> u16 {
        match self {
            Self::Invalid => 400,
            Self::Unauthorized => 401,
            Self::PathOutsideHome => 403,
            Self::NotFound | Self::PathNotFound => 404,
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
            | Self::SettingsConflict
            | Self::CheckpointUnavailable => 409,
            Self::Unsupported | Self::NotAGitRepo | Self::GhMissing | Self::GhLoggedOut => 422,
            Self::RateLimited => 429,
            Self::GitFailed | Self::PeerRejected => 502,
            Self::PersistenceFailed | Self::PeerUnreachable => 503,
            /* unknown outcome; publish converges on retry */
            Self::GitTimeout | Self::PeerNoReply => 504,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorReply {
    pub environment_id: Option<EnvironmentId>,
    pub error: ErrorCode,
    pub message: String,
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
}
