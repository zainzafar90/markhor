use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* matches in one chat, oldest first */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatFindResults {
    pub environment_id: EnvironmentId,
    pub query: String,
    pub ordinals: Vec<u64>,
    /* counts[i] matches sit in ordinals[i] */
    pub counts: Vec<u32>,
    /* newer blocks are counted by the client */
    pub newest_ordinal: u64,
    /* true: only the newest blocks are listed */
    pub truncated: bool,
}
