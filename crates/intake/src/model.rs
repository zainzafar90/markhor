//! Durable records returned by the store and their error vocabulary.

use serde::{Deserialize, Serialize};

/// Conversation defaults. `settings_revision` advances on every change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Defaults {
    pub harness: String,
    pub model: String,
    pub permission_policy_ref: String,
    pub workspace: String,
}

/// Effective configuration frozen at acceptance; never re-resolved later.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub harness: String,
    pub model: String,
    pub permission_policy_ref: String,
    pub workspace: String,
    pub settings_revision: i64,
}

/// Immutable original acceptance receipt. Mutable lifecycle status lives in
/// `queue_items` and is reported beside, never inside, this record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub command_id: String,
    pub conversation_id: String,
    pub kind: String,
    pub fingerprint: String,
    pub origin_device: String,
    pub acceptance_state: String,
    pub queue_position: i64,
    pub journal_generation: i64,
    pub event_seq: i64,
    pub resulting_revision: i64,
    pub accepted_at: String,
    pub snapshot: Snapshot,
}

/// Result of an accept call. `replayed` is true when an earlier commit
/// already owned this command ID and the stored receipt was returned.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accepted {
    pub receipt: Receipt,
    pub status: String,
    pub replayed: bool,
    /// Environment that holds this receipt, so clients can bind replies to
    /// the environment they submitted to. Not part of the frozen receipt.
    pub environment_id: String,
}

/// Read identity of this server's environment (PROTOCOL §6, §10).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvironmentInfo {
    pub environment_id: String,
    pub journal_generation: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueEntry {
    pub position: i64,
    pub command_id: String,
    pub model: String,
    pub event_seq: i64,
}

/// Rebuildable projection read, with the committed watermark it reflects.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueView {
    pub environment_id: String,
    pub conversation_id: String,
    pub journal_generation: i64,
    pub watermark: i64,
    pub entries: Vec<QueueEntry>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum IntakeError {
    /// Malformed request; nothing was stored.
    Invalid(String),
    /// Kind is recognised but not supported; nothing was stored or queued.
    Unsupported(String),
    UnknownConversation,
    UnknownCommand,
    /// `expected_environment_id` named another environment. Checked before
    /// idempotency, so nothing was replayed, stored or appended.
    EnvironmentMismatch {
        actual: String,
    },
    /// The command ID is bound to a different submitted intent (fingerprint).
    /// The original record is preserved and is not disclosed here.
    IdConflict,
    /// Conditional mutation saw a different revision than expected.
    RevisionConflict {
        current: i64,
    },
    /// The client claims a revision the server never committed.
    ResyncRequired {
        current: i64,
    },
    /// The transaction did not commit; no acknowledgement may be sent.
    Persistence(String),
}

impl From<rusqlite::Error> for IntakeError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Persistence(error.to_string())
    }
}

impl std::fmt::Display for IntakeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for IntakeError {}
