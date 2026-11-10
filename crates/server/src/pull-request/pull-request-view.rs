use markhor_contract::git_status::PrState;
use markhor_contract::pull_request_detail::PrHeader;
use markhor_contract::pull_request_facts::{Mergeable, PrFailure, ReviewDecision};
use serde::Deserialize;

use crate::git::gh_host::configured_host_ok;
use crate::git::pr_read::valid_oid;
use crate::pull_request::gh::{JSON_CAP, read_text};
use crate::pull_request::json::{Author, author_name, unreadable};
use crate::pull_request::repo::Scope;
use crate::pull_request::text::clean;

const FIELDS: &str = "number,url,title,body,author,state,isDraft,headRefName,baseRefName,headRefOid,reviewDecision,mergeable,autoMergeRequest,additions,deletions,changedFiles,updatedAt,labels,reviewRequests";
const TITLE_CAP: usize = 500;
const BODY_CAP: usize = 64 * 1024;
const NAME_CAP: usize = 255;

#[derive(Deserialize)]
struct Raw {
    number: u64,
    url: String,
    title: String,
    #[serde(default)]
    body: Option<String>,
    author: Option<Author>,
    state: String,
    #[serde(rename = "isDraft")]
    draft: bool,
    #[serde(rename = "headRefName")]
    head_branch: String,
    #[serde(rename = "baseRefName")]
    base_branch: String,
    #[serde(rename = "headRefOid")]
    head: String,
    #[serde(rename = "reviewDecision", default)]
    review: Option<String>,
    #[serde(default)]
    mergeable: Option<String>,
    #[serde(rename = "autoMergeRequest", default)]
    auto_merge: Option<serde_json::Value>,
    additions: Option<u32>,
    deletions: Option<u32>,
    #[serde(rename = "changedFiles")]
    changed_files: Option<u32>,
    #[serde(rename = "updatedAt")]
    updated_at: String,
    #[serde(default)]
    labels: Vec<Label>,
    #[serde(rename = "reviewRequests", default)]
    requests: Vec<Requested>,
}

#[derive(Deserialize)]
pub struct Label {
    pub name: String,
}

/* a team has no login */
#[derive(Deserialize)]
pub struct Requested {
    #[serde(default)]
    pub login: Option<String>,
}

const LABELS_KEPT: usize = 100;
const LABEL_CAP: usize = 100;

pub fn label_names(labels: &[Label]) -> Vec<String> {
    labels
        .iter()
        .take(LABELS_KEPT)
        .map(|label| clean(&label.name, LABEL_CAP).0)
        .collect()
}

pub fn reviewer_logins(requests: &[Requested]) -> Vec<String> {
    requests
        .iter()
        .filter_map(|request| request.login.clone())
        .collect()
}

pub async fn read_header(scope: Scope<'_>, number: u64) -> Result<PrHeader, PrFailure> {
    let number_text = number.to_string();

    let args = [
        "pr",
        "view",
        &number_text,
        "--json",
        FIELDS,
        "--repo",
        scope.repo,
    ];

    let text = read_text(scope.dir, &args, JSON_CAP).await?;
    let header = parse_header(&text, number)?;

    /* reply must match the asked repo */
    if !header.repo.eq_ignore_ascii_case(scope.repo) {
        return Err(unreadable("pr view", "answered for another repository"));
    }

    Ok(header)
}

pub fn parse_header(text: &str, asked: u64) -> Result<PrHeader, PrFailure> {
    let raw: Raw = serde_json::from_str(text).map_err(|error| unreadable("pr view", error))?;

    if raw.number != asked {
        return Err(unreadable("pr view", "answered for another pull request"));
    }

    if !valid_oid(&raw.head) {
        return Err(unreadable("pr view", "head is not a full commit id"));
    }

    let repo =
        repo_of_url(&raw.url).ok_or_else(|| unreadable("pr view", "not a github.com url"))?;

    let state = state_of(&raw.state, raw.draft)?;
    let (body, body_cut) = clean(raw.body.as_deref().unwrap_or_default(), BODY_CAP);

    Ok(PrHeader {
        repo,
        number: raw.number,
        url: clean(&raw.url, 2048).0,
        title: clean(&raw.title, TITLE_CAP).0,
        body,
        body_cut,
        author: author_name(raw.author.as_ref()),
        state,
        head_branch: clean(&raw.head_branch, NAME_CAP).0,
        base_branch: clean(&raw.base_branch, NAME_CAP).0,
        head_sha: raw.head,
        review: review_of(raw.review.as_deref()),
        mergeable: mergeable_of(raw.mergeable.as_deref()),
        auto_merge: raw.auto_merge.is_some(),
        labels: label_names(&raw.labels),
        reviewers: reviewer_logins(&raw.requests),
        additions: raw.additions,
        deletions: raw.deletions,
        changed_files: raw.changed_files,
        updated_at: raw.updated_at,
        reason: None,
    })
}

/* exact host, never a lookalike */
pub fn repo_of_url(url: &str) -> Option<String> {
    let path = https_path(url)?;
    let mut parts = path.split('/');
    let owner = parts.next().filter(|part| !part.is_empty())?;
    let name = parts.next().filter(|part| !part.is_empty())?;

    Some(format!("{owner}/{name}"))
}

/* path of an https url on allowed host */
pub fn https_path(url: &str) -> Option<&str> {
    let (host, path) = url.strip_prefix("https://")?.split_once('/')?;

    configured_host_ok(host).then_some(path)
}

pub fn state_of(state: &str, draft: bool) -> Result<PrState, PrFailure> {
    match (state, draft) {
        ("OPEN", true) => Ok(PrState::Draft),
        ("OPEN", false) => Ok(PrState::Open),
        ("MERGED", _) => Ok(PrState::Merged),
        ("CLOSED", _) => Ok(PrState::Closed),
        (other, _) => Err(unreadable("pr view", format!("state {other}"))),
    }
}

/* empty means no review required */
pub fn review_of(decision: Option<&str>) -> Option<ReviewDecision> {
    match decision? {
        "APPROVED" => Some(ReviewDecision::Approved),
        "CHANGES_REQUESTED" => Some(ReviewDecision::ChangesRequested),
        "REVIEW_REQUIRED" => Some(ReviewDecision::ReviewRequired),
        "" => Some(ReviewDecision::NotRequired),
        _ => None,
    }
}

pub fn mergeable_of(state: Option<&str>) -> Mergeable {
    match state {
        Some("MERGEABLE") => Mergeable::Clean,
        Some("CONFLICTING") => Mergeable::Conflicting,
        _ => Mergeable::Unknown,
    }
}

#[cfg(test)]
#[path = "pull-request-view-tests.rs"]
mod tests;
