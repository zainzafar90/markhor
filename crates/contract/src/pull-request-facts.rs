use serde::{Deserialize, Serialize};

pub const PR_LIST_PAGE: u32 = 50;

/* never a silent cut */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrCut {
    pub shown: u32,
    pub total: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    Approved,
    ChangesRequested,
    ReviewRequired,
    /* distinct from unknown, which is null */
    NotRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mergeable {
    Clean,
    Conflicting,
    Unknown,
}

/* any unknown input is never ready */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrReason {
    ChecksFailing,
    ChangesRequested,
    ReviewRequested,
    ConflictsWithBase,
    ReadyToMerge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrGroup {
    NeedsYou,
    Yours,
    Others,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrFailureClass {
    GhMissing,
    GhLoggedOut,
    GhRateLimited,
    PrNotFound,
    GhUnreachable,
    GhTimeout,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrFailure {
    pub class: PrFailureClass,
    /* null when the host gave no time */
    pub reset_at: Option<String>,
}

/* a failed section leaves the others */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "data", rename_all = "snake_case")]
pub enum PrSection<T> {
    Ready(T),
    Failed(PrFailure),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrPart {
    Header,
    Checks,
    Conversation,
    Files,
}

/* journaled; devices re-read these parts */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrUpdated {
    pub repo: String,
    pub number: u64,
    pub head: Option<String>,
    pub parts: Vec<PrPart>,
}
