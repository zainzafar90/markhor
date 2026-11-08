use serde::Deserialize;

use crate::pull_request::json::{PageInfo, present};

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
    #[serde(rename = "headRefOid")]
    pub head: String,
    #[serde(rename = "viewerDidAuthor", default)]
    pub authored: Option<bool>,
    #[serde(
        rename = "viewerLatestReviewRequest",
        default,
        deserialize_with = "present"
    )]
    pub requested: Option<Option<serde::de::IgnoredAny>>,
    pub commits: Commits,
}

#[derive(Deserialize)]
pub struct Commits {
    pub nodes: Vec<CommitNode>,
}

#[derive(Deserialize)]
pub struct CommitNode {
    pub commit: Commit,
}

#[derive(Deserialize)]
pub struct Commit {
    #[serde(rename = "statusCheckRollup")]
    pub rollup: Option<Rollup>,
}

#[derive(Deserialize)]
pub struct Rollup {
    pub contexts: Contexts,
}

#[derive(Deserialize)]
pub struct Contexts {
    #[serde(rename = "totalCount")]
    pub total: u32,
    pub nodes: Vec<Context>,
    #[serde(rename = "pageInfo", default)]
    pub page: PageInfo,
}

#[derive(Deserialize)]
#[serde(tag = "__typename")]
pub enum Context {
    CheckRun {
        name: String,
        status: String,
        conclusion: Option<String>,
        #[serde(rename = "detailsUrl")]
        url: Option<String>,
        #[serde(rename = "startedAt")]
        started: Option<String>,
        #[serde(rename = "completedAt")]
        completed: Option<String>,
        #[serde(rename = "isRequired")]
        required: Option<bool>,
    },
    StatusContext {
        context: String,
        state: String,
        #[serde(rename = "targetUrl")]
        url: Option<String>,
        #[serde(rename = "isRequired")]
        required: Option<bool>,
    },
}
