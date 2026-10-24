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
}

impl ErrorCode {
    pub fn http_status(self) -> u16 {
        match self {
            Self::Invalid => 400,
            Self::Unauthorized => 401,
            Self::NotFound => 404,
            Self::CommandIdConflict
            | Self::ConversationIdConflict
            | Self::EnvironmentMismatch
            | Self::RunMismatch
            | Self::ApprovalResolved
            | Self::QuestionAnswered => 409,
            Self::Unsupported => 422,
            Self::RateLimited => 429,
            Self::PersistenceFailed => 503,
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
}
