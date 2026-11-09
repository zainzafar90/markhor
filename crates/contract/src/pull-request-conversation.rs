use serde::{Deserialize, Serialize};

use crate::pull_request_facts::PrCut;
use crate::pull_request_write::PrReaction;

/* mine: the viewer reacted this way */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrReactionCount {
    pub content: PrReaction,
    pub count: u32,
    pub mine: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrComment {
    pub id: String,
    pub author: String,
    pub bot: bool,
    pub body: String,
    pub body_cut: bool,
    pub created_at: String,
    pub url: Option<String>,
    /* the host decides, not the client */
    #[serde(default, skip_serializing_if = "is_false")]
    pub can_edit: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reactions: Vec<PrReactionCount>,
}

fn is_false(value: &bool) -> bool {
    !*value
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
    pub body_cut: bool,
    pub submitted_at: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reactions: Vec<PrReactionCount>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrSide {
    Left,
    Right,
}

/* null line: the line no longer exists */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrThread {
    pub id: String,
    pub path: String,
    pub line: Option<u32>,
    pub start_line: Option<u32>,
    pub side: PrSide,
    pub outdated: bool,
    pub resolved: bool,
    /* the host decides, not the client */
    pub can_resolve: bool,
    pub comments: Vec<PrComment>,
    pub comments_cut: PrCut,
}

/* each list reports its own cut */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrConversation {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub body_reactions: Vec<PrReactionCount>,
    pub comments: Vec<PrComment>,
    pub comments_cut: PrCut,
    pub reviews: Vec<PrReview>,
    pub reviews_cut: PrCut,
    pub threads: Vec<PrThread>,
    pub threads_cut: PrCut,
}
