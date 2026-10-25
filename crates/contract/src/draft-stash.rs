use serde::{Deserialize, Serialize};

use crate::ids::{EnvironmentId, StashId};

/* client-chosen id, so a retried save dedupes */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveStash {
    pub stash_id: StashId,
    pub text: String,
}

/* preview only; the text comes back on take */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StashSummary {
    pub stash_id: StashId,
    pub preview: String,
    pub bytes: u64,
    pub saved_at: String,
}

/* newest first */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StashList {
    pub environment_id: EnvironmentId,
    pub entries: Vec<StashSummary>,
    pub limit: u32,
}

/* dropped: the oldest, pushed out by the cap */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StashSaved {
    pub environment_id: EnvironmentId,
    pub entry: StashSummary,
    pub dropped: Option<StashSummary>,
}

/* the entry is gone from every device */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StashTaken {
    pub environment_id: EnvironmentId,
    pub stash_id: StashId,
    pub text: String,
}
