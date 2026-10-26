use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;
use crate::pull_request_write::{PrLineComment, PrVerdict};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrDraftKind {
    Comment,
    Reply,
    Review,
}

/* what a client keeps for one unsent comment, reply or review */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrDraftBody {
    pub kind: PrDraftKind,
    /* the thread a reply answers; null for the other kinds */
    pub thread_id: Option<String>,
    pub text: String,
    /* review only */
    pub verdict: Option<PrVerdict>,
    /* the head the review was written against; review only */
    pub head: Option<String>,
    pub line_comments: Vec<PrLineComment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrDraft {
    pub updated_at: String,
    pub draft: PrDraftBody,
}

/* kept on the server per PR, so a reload or a second device keeps them */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrDraftList {
    pub environment_id: EnvironmentId,
    pub repo: String,
    pub number: u64,
    pub drafts: Vec<PrDraft>,
}
