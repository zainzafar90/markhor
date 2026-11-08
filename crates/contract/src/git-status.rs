use serde::{Deserialize, Serialize};

use crate::git::DiffFileStatus;
use crate::ids::{ConversationId, EnvironmentId};

/* past these the lists say truncated */
pub const STATUS_FILE_CAP: usize = 500;
pub const BRANCH_LIST_CAP: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrState {
    Open,
    Draft,
    Merged,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChecksSummary {
    Passing,
    Failing,
    Pending,
    #[serde(rename = "none")]
    NoChecks,
}

/* null until a refresh asked the host */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrSummary {
    pub number: u64,
    pub url: String,
    pub state: Option<PrState>,
    pub checks: Option<ChecksSummary>,
    pub head: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrUnavailable {
    GhMissing,
    GhLoggedOut,
    Unreachable,
    NotGithub,
}

/* what the fetch behind a refresh did */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FetchState {
    NotRun,
    Done,
    AuthFailed,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitChangedFile {
    pub path: String,
    pub old_path: Option<String>,
    pub status: DiffFileStatus,
    /* a submodule pointer, not a file */
    #[serde(default, skip_serializing_if = "is_false")]
    pub submodule: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

/* one light read; no diff bodies */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitStatusReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub folder: String,
    pub branch: Option<String>,
    pub base_branch: String,
    pub default_branch: Option<String>,
    pub detached: bool,
    pub no_commits: bool,
    pub remote: Option<String>,
    pub upstream: Option<String>,
    pub ahead: Option<u32>,
    pub behind: Option<u32>,
    pub uncommitted: u32,
    /* null when git could not tell */
    pub unpushed: Option<u32>,
    pub files: Vec<GitChangedFile>,
    pub files_truncated: bool,
    pub pr: Option<PrSummary>,
    /* set only by a refresh */
    pub pr_unavailable: Option<PrUnavailable>,
    pub fetch: FetchState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitBranchList {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub current: Option<String>,
    pub branches: Vec<String>,
    pub truncated: bool,
}
