use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* user turns, grouped to fit the strip */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineTurns {
    pub environment_id: EnvironmentId,
    pub turns: u64,
    /* 0 when the chat has no turns */
    pub last_ordinal: u64,
    pub groups: Vec<TurnGroup>,
}

/* ordinal is the group's first user message */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnGroup {
    pub ordinal: u64,
    pub turns: u32,
    /* true when any turn in the group is bookmarked */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bookmarked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnPreview {
    pub environment_id: EnvironmentId,
    pub ordinal: u64,
    pub prompt: String,
    pub reply: Option<String>,
}
