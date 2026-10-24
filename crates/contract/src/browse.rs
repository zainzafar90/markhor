use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowseEntry {
    pub name: String,
    pub is_dir: bool,
    pub is_git_repo: bool,
}

/* home is absolute; path is relative to it */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowsePage {
    pub environment_id: EnvironmentId,
    pub home: String,
    pub path: String,
    pub entries: Vec<BrowseEntry>,
    pub next_cursor: Option<String>,
}
