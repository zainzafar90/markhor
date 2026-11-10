use serde::{Deserialize, Serialize};

use crate::git_status::PrState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrStackItem {
    pub number: u64,
    pub title: String,
    pub state: PrState,
}

/* parent first; open pull requests only */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrStack {
    pub items: Vec<PrStackItem>,
}
