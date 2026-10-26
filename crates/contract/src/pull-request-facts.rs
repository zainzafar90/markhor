use serde::{Deserialize, Serialize};

pub const PR_LIST_PAGE: u32 = 50;

/* a list cut short says how many it shows of how many */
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
    /* the host asks for no review */
    NotRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mergeable {
    Clean,
    Conflicting,
    Unknown,
}

/* the plain-word reason a PR needs you; any unknown input is never ready */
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

/* why one section of a read could not load */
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
    /* when the host lifts a rate limit, if it said */
    pub reset_at: Option<String>,
}

/* a failed section leaves the others on screen */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "data", rename_all = "snake_case")]
pub enum PrSection<T> {
    Ready(T),
    Failed(PrFailure),
}

/* which parts of a PR a write or a refresh changed */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrPart {
    Header,
    Checks,
    Conversation,
    Files,
}

/* journaled so every device re-reads the parts */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrUpdated {
    pub repo: String,
    pub number: u64,
    pub head: Option<String>,
    pub parts: Vec<PrPart>,
}
