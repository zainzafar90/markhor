use serde::Deserialize;

use crate::pull_request::json::{Author, PageInfo};

#[derive(Deserialize)]
pub struct Envelope {
    pub data: Option<Data>,
}

#[derive(Deserialize)]
pub struct Data {
    pub repository: Option<Repository>,
}

#[derive(Deserialize)]
pub struct Repository {
    #[serde(rename = "pullRequest")]
    pub pull_request: Option<Pull>,
}

#[derive(Deserialize)]
pub struct Pull {
    #[serde(rename = "reactionGroups", default)]
    pub reactions: Vec<RawReactionGroup>,
    pub comments: Connection<RawComment>,
    pub reviews: Connection<RawReview>,
    #[serde(rename = "reviewThreads")]
    pub threads: Connection<RawThread>,
}

#[derive(Deserialize)]
pub struct Connection<T> {
    #[serde(rename = "totalCount")]
    pub total: u32,
    pub nodes: Vec<T>,
    #[serde(rename = "pageInfo", default)]
    pub page: PageInfo,
}

#[derive(Deserialize)]
pub struct RawComment {
    #[serde(rename = "databaseId")]
    pub id: u64,
    pub author: Option<Author>,
    pub body: String,
    #[serde(rename = "createdAt")]
    pub created: String,
    pub url: Option<String>,
    #[serde(rename = "viewerCanUpdate", default)]
    pub can_edit: bool,
    #[serde(rename = "reactionGroups", default)]
    pub reactions: Vec<RawReactionGroup>,
}

#[derive(Deserialize)]
pub struct RawReview {
    #[serde(rename = "databaseId")]
    pub id: u64,
    pub author: Option<Author>,
    pub state: String,
    pub body: String,
    #[serde(rename = "submittedAt")]
    pub submitted: Option<String>,
    #[serde(rename = "reactionGroups", default)]
    pub reactions: Vec<RawReactionGroup>,
}

#[derive(Deserialize)]
pub struct RawThread {
    pub id: String,
    #[serde(rename = "isResolved")]
    pub resolved: bool,
    #[serde(rename = "isOutdated")]
    pub outdated: bool,
    #[serde(rename = "viewerCanResolve")]
    pub can_resolve: bool,
    pub path: String,
    pub line: Option<u32>,
    #[serde(rename = "startLine")]
    pub start_line: Option<u32>,
    #[serde(rename = "diffSide")]
    pub side: String,
    pub comments: Connection<RawComment>,
}

#[derive(Deserialize)]
pub struct RawReactionGroup {
    pub content: String,
    #[serde(rename = "viewerHasReacted", default)]
    pub mine: bool,
    pub reactors: RawReactors,
}

#[derive(Deserialize)]
pub struct RawReactors {
    #[serde(rename = "totalCount")]
    pub total: u32,
}
