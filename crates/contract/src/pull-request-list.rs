use serde::{Deserialize, Serialize};

use crate::git_status::{ChecksSummary, PrState};
use crate::ids::{EnvironmentId, ProjectId};
use crate::pull_request_facts::{PrGroup, PrReason, ReviewDecision};
use crate::pull_request_stack::PrStack;

/* null means unknown */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrListRow {
    pub number: u64,
    pub url: String,
    pub title: String,
    pub author: String,
    pub head_branch: String,
    pub base_branch: String,
    pub draft: bool,
    pub state: PrState,
    pub labels: Vec<String>,
    pub checks: Option<ChecksSummary>,
    pub review: Option<ReviewDecision>,
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
    pub updated_at: String,
    pub group: PrGroup,
    pub reason: Option<PrReason>,
}

/* grouped Needs you, Yours, Others */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrList {
    pub environment_id: EnvironmentId,
    pub project_id: ProjectId,
    pub repo: String,
    pub rows: Vec<PrListRow>,
    pub next_cursor: Option<String>,
    /* absent from old servers */
    #[serde(default)]
    pub stacks: Vec<PrStack>,
}

/* open when the client names no state */
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrListState {
    #[default]
    Open,
    Closed,
    Merged,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrListFilter {
    #[serde(default)]
    pub state: PrListState,
    #[serde(default)]
    pub mine: bool,
    #[serde(default)]
    pub review_requested: bool,
    /* drafts only */
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub label: Option<String>,
}
