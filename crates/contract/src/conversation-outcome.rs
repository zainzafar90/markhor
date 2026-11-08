use serde::{Deserialize, Serialize};

use crate::event::RunEndStatus;
use crate::ids::{ApprovalId, QuestionId};

/* longest failure reason a summary carries */
pub const REASON_MAX_CHARS: usize = 200;

/* how the chat's last run ended */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastRunOutcome {
    pub status: RunEndStatus,
    /* redacted; at most REASON_MAX_CHARS */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/* the item a needs-attention chat is waiting on */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PendingAsk {
    Approval {
        approval_id: ApprovalId,
        summary: String,
    },
    Question {
        question_id: QuestionId,
        summary: String,
    },
    /* a newer server's ask; open the chat */
    #[serde(other)]
    Unknown,
}
