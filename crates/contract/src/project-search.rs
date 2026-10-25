use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* text is one line, cut around the first match */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSearchHit {
    pub line: u32,
    pub text: String,
}

/* more: matches in this file that are not listed */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSearchFile {
    pub path: String,
    pub hits: Vec<ProjectSearchHit>,
    pub more: u32,
}

/* paths are relative to root; files keep git's order */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSearchResults {
    pub environment_id: EnvironmentId,
    pub root: String,
    pub query: String,
    pub files: Vec<ProjectSearchFile>,
    /* true: the listed-match cap stopped the search */
    pub capped: bool,
    /* true: the time or byte cap cut the search short */
    pub partial: bool,
}
