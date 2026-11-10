use std::cmp::Reverse;
use std::path::Path;

use markhor_contract::git_status::PrState;
use markhor_contract::pull_request_facts::{PR_LIST_PAGE, PrFailure, PrGroup};
use markhor_contract::pull_request_list::{PrListFilter, PrListRow};
use serde::Deserialize;
use serde_json::Value;

use crate::git::pr_read::summarize_checks;
use crate::pull_request::assess::{Facts, Viewer, group, reason};
use crate::pull_request::gh::{JSON_CAP, read_text};
use crate::pull_request::json::{Author, author_name, unreadable};
use crate::pull_request::list_filter::gh_args;
use crate::pull_request::repo::Scope;
use crate::pull_request::text::clean;
use crate::pull_request::view::{
    Label, Requested, label_names, mergeable_of, repo_of_url, review_of, reviewer_logins, state_of,
};

const FIELDS: &str = "number,url,title,author,headRefName,baseRefName,isCrossRepository,isDraft,statusCheckRollup,reviewDecision,reviewRequests,state,labels,mergeable,additions,deletions,updatedAt";

#[derive(Deserialize)]
struct Raw {
    number: u64,
    url: String,
    title: String,
    author: Option<Author>,
    #[serde(rename = "headRefName")]
    head_branch: String,
    #[serde(rename = "baseRefName")]
    base_branch: String,
    #[serde(rename = "isDraft")]
    draft: bool,
    #[serde(rename = "statusCheckRollup", default)]
    rollup: Option<Value>,
    #[serde(rename = "reviewDecision", default)]
    review: Option<String>,
    #[serde(rename = "reviewRequests", default)]
    requests: Vec<Requested>,
    state: String,
    #[serde(default)]
    labels: Vec<Label>,
    #[serde(default)]
    mergeable: Option<String>,
    additions: Option<u32>,
    deletions: Option<u32>,
    #[serde(rename = "updatedAt")]
    updated_at: String,
}

pub fn fetch_limit(cursor: usize) -> usize {
    cursor + PR_LIST_PAGE as usize + 1
}

pub async fn read_login(dir: &Path) -> Result<String, PrFailure> {
    let text = read_text(dir, &["api", "user", "-q", ".login"], 4096).await?;
    let login = text.trim();

    if login.is_empty() {
        return Err(unreadable("api user", "no login"));
    }

    Ok(login.to_owned())
}

pub async fn read_rows(
    scope: Scope<'_>,
    filter: &PrListFilter,
    limit: usize,
) -> Result<Vec<Value>, PrFailure> {
    let limit_text = limit.to_string();
    let filters = gh_args(filter);
    let mut args = vec!["pr", "list", "--limit", &limit_text, "--json", FIELDS];

    args.extend(filters.iter().map(String::as_str));
    args.extend(["--repo", scope.repo]);

    let text = read_text(scope.dir, &args, JSON_CAP).await?;

    serde_json::from_str(&text).map_err(|error| unreadable("pr list", error))
}

/* pages follow gh order, groups stay in-page */
pub fn page_of(
    listed: &[Value],
    cursor: usize,
    login: &str,
) -> Result<(Vec<PrListRow>, Option<String>), PrFailure> {
    let size = PR_LIST_PAGE as usize;
    let window = listed.iter().skip(cursor).take(size);

    let mut rows = window
        .map(|value| row_of(value, login))
        .collect::<Result<Vec<_>, _>>()?;

    let next = (listed.len() > cursor + size).then(|| (cursor + size).to_string());

    rows.sort_by_key(|row| (group_rank(row.group), Reverse(row.updated_at.clone())));

    Ok((rows, next))
}

pub fn repo_of_rows(listed: &[Value]) -> Option<String> {
    listed
        .first()
        .and_then(|value| value["url"].as_str())
        .and_then(repo_of_url)
}

fn group_rank(group: PrGroup) -> u8 {
    match group {
        PrGroup::NeedsYou => 0,
        PrGroup::Yours => 1,
        PrGroup::Others => 2,
    }
}

fn row_of(value: &Value, login: &str) -> Result<PrListRow, PrFailure> {
    let raw = Raw::deserialize(value).map_err(|error| unreadable("pr list", error))?;
    let checks = raw.rollup.as_ref().map(summarize_checks);

    let mine = raw
        .author
        .as_ref()
        .is_some_and(|author| author.login == login);

    let reviewers = reviewer_logins(&raw.requests);
    let asked = reviewers.iter().any(|requested| requested == login);
    let state = state_of(&raw.state, raw.draft)?;

    let facts = Facts {
        open: matches!(state, PrState::Open | PrState::Draft),
        draft: raw.draft,
        checks,
        review: review_of(raw.review.as_deref()),
        mergeable: mergeable_of(raw.mergeable.as_deref()),
        viewer: Viewer {
            authored: Some(mine),
            requested: Some(asked),
        },
    };

    let group = group(&facts);
    let why = (group != PrGroup::Others).then(|| reason(&facts)).flatten();

    Ok(PrListRow {
        number: raw.number,
        url: clean(&raw.url, 2048).0,
        title: clean(&raw.title, 500).0,
        author: author_name(raw.author.as_ref()),
        head_branch: clean(&raw.head_branch, 255).0,
        base_branch: clean(&raw.base_branch, 255).0,
        draft: raw.draft,
        state,
        labels: label_names(&raw.labels),
        checks,
        review: facts.review,
        additions: raw.additions,
        deletions: raw.deletions,
        updated_at: raw.updated_at,
        group,
        reason: why,
    })
}

#[cfg(test)]
#[path = "pull-request-list-tests.rs"]
mod tests;
