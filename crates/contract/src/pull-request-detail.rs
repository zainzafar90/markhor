use serde::{Deserialize, Serialize};

use crate::git::{DiffFileStatus, DiffPatch};
use crate::git_status::{ChecksSummary, PrState};
use crate::ids::EnvironmentId;
use crate::pull_request_conversation::PrConversation;
use crate::pull_request_facts::{Mergeable, PrCut, PrReason, PrSection, ReviewDecision};

/* null counts and decisions are unknown, never zero */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrHeader {
    pub repo: String,
    pub number: u64,
    pub url: String,
    pub title: String,
    pub body: String,
    pub body_cut: bool,
    pub author: String,
    pub state: PrState,
    pub head_branch: String,
    pub base_branch: String,
    pub head_sha: String,
    pub review: Option<ReviewDecision>,
    pub mergeable: Mergeable,
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
    pub changed_files: Option<u32>,
    pub updated_at: String,
    pub reason: Option<PrReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrCheckState {
    Failing,
    Pending,
    Passing,
    Skipped,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrCheck {
    pub name: String,
    pub state: PrCheckState,
    /* null when the host does not say */
    pub required: Option<bool>,
    pub duration_ms: Option<u64>,
    pub details_url: Option<String>,
    /* a GitHub Actions run that Re-run failed checks can start again */
    pub rerunnable: bool,
}

/* read for one head only; failing first, then pending, then the rest */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrChecks {
    pub head_sha: String,
    pub summary: ChecksSummary,
    pub checks: Vec<PrCheck>,
    pub cut: PrCut,
}

/* a listed file; its patch loads on demand */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrFile {
    pub path: String,
    pub old_path: Option<String>,
    pub status: DiffFileStatus,
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
    pub binary: bool,
    pub too_large: bool,
}

/* the host's diff against the base, capped as the chat diff */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrFiles {
    pub head_sha: String,
    pub files: Vec<PrFile>,
    pub cut: PrCut,
}

/* the header is the read; each other section may fail alone */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrDetail {
    pub environment_id: EnvironmentId,
    pub header: PrHeader,
    pub checks: PrSection<PrChecks>,
    pub conversation: PrSection<PrConversation>,
    pub files: PrSection<PrFiles>,
}

/* one file's patch at the head the file list showed */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrPatchReply {
    pub environment_id: EnvironmentId,
    pub repo: String,
    pub number: u64,
    pub head_sha: String,
    pub path: String,
    pub patch: DiffPatch,
}
