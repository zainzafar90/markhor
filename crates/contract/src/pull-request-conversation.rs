use serde::{Deserialize, Serialize};

use crate::pull_request_facts::PrCut;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrComment {
    pub id: String,
    pub author: String,
    pub bot: bool,
    pub body: String,
    pub created_at: String,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrReviewVerdict {
    Approved,
    ChangesRequested,
    Commented,
    Dismissed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrReview {
    pub id: String,
    pub author: String,
    pub bot: bool,
    pub verdict: PrReviewVerdict,
    pub body: String,
    pub submitted_at: String,
}

/* the side of the diff a line comment sits on */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrSide {
    Left,
    Right,
}

/* line is null when the line no longer exists; outdated says so */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrThread {
    pub id: String,
    pub path: String,
    pub line: Option<u32>,
    pub start_line: Option<u32>,
    pub side: PrSide,
    pub outdated: bool,
    pub resolved: bool,
    /* the host says whether you may resolve it */
    pub can_resolve: bool,
    pub comments: Vec<PrComment>,
}

/* top-level comments, reviews and review threads, each with its own cut */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrConversation {
    pub comments: Vec<PrComment>,
    pub comments_cut: PrCut,
    pub reviews: Vec<PrReview>,
    pub threads: Vec<PrThread>,
    pub threads_cut: PrCut,
}
