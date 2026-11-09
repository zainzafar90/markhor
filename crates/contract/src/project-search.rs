use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* text is one line around the first match */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSearchHit {
    pub line: u32,
    pub text: String,
}

/* more: matches in this file not listed */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSearchFile {
    pub path: String,
    pub hits: Vec<ProjectSearchHit>,
    pub more: u32,
    /* true: the cap stopped the count (N+) */
    #[serde(default)]
    pub more_capped: bool,
    /* reference folder id; absent: the chat folder */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root_id: Option<String>,
}

/* paths relative to root; git's order */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSearchResults {
    pub environment_id: EnvironmentId,
    pub root: String,
    pub query: String,
    pub files: Vec<ProjectSearchFile>,
    /* true: the listed-match cap stopped the search */
    pub capped: bool,
    /* true: a time or byte cap cut it */
    pub partial: bool,
    /* true: index still building, so a scan answered */
    #[serde(default)]
    pub indexing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchIndexState {
    Ready,
    Indexing,
    /* too large or unreadable: searches scan instead */
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSearchWarm {
    pub environment_id: EnvironmentId,
    pub state: SearchIndexState,
}
