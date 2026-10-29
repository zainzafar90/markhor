use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaseKind {
    Local,
    Remote,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaseCandidate {
    pub name: String,
    pub kind: BaseKind,
    pub commit: String,
    pub current: bool,
    pub is_default: bool,
}

/* current is null on a detached head */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaseList {
    pub environment_id: EnvironmentId,
    pub current: Option<String>,
    pub default_branch: Option<String>,
    pub detached: bool,
    pub bases: Vec<BaseCandidate>,
}

/* what happened to the base's upstream before branching */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum BaseFetch {
    Fetched,
    NoUpstream,
    FellBack { reason: String },
}
