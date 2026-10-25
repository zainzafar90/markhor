use serde::{Deserialize, Serialize};

use crate::attachment::AttachmentRef;
use crate::command::Receipt;
use crate::ids::{EnvironmentId, JournalGeneration};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Allowed,
    Denied,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptedCommand {
    #[serde(flatten)]
    pub receipt: Receipt,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<AttachmentRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunEndStatus {
    Completed,
    Failed,
    Interrupted,
}

/* sent on the stream, never journaled */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResyncRequired {
    pub environment_id: EnvironmentId,
    pub journal_generation: JournalGeneration,
    pub reason: String,
}
