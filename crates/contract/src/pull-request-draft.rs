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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrDraftBody {
    pub kind: PrDraftKind,
    /* reply only */
    pub thread_id: Option<String>,
    pub text: String,
    pub verdict: Option<PrVerdict>,
    /* review only; head read against */
    pub head: Option<String>,
    pub line_comments: Vec<PrLineComment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrDraft {
    pub updated_at: String,
    /* grows with every save: a send names the one it went out with */
    pub revision: u64,
    pub draft: PrDraftBody,
}

/* kept on the server per PR */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrDraftList {
    pub environment_id: EnvironmentId,
    pub repo: String,
    pub number: u64,
    pub drafts: Vec<PrDraft>,
}
