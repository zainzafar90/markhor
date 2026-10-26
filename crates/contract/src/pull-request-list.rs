use serde::{Deserialize, Serialize};

use crate::git_status::ChecksSummary;
use crate::ids::{EnvironmentId, ProjectId};
use crate::pull_request_facts::{PrGroup, PrReason, ReviewDecision};

/* open PRs only; null means the host did not say */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrListRow {
    pub number: u64,
    pub url: String,
    pub title: String,
    pub author: String,
    pub head_branch: String,
    pub base_branch: String,
    pub draft: bool,
    pub checks: Option<ChecksSummary>,
    pub review: Option<ReviewDecision>,
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
    pub updated_at: String,
    pub group: PrGroup,
    pub reason: Option<PrReason>,
}

/* one page; rows come grouped Needs you, Yours, Others */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrList {
    pub environment_id: EnvironmentId,
    pub project_id: ProjectId,
    pub repo: String,
    pub rows: Vec<PrListRow>,
    pub next_cursor: Option<String>,
}
