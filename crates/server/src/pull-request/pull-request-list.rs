use std::cmp::Reverse;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;
use zenro_contract::pull_request_facts::{PR_LIST_PAGE, PrFailure, PrGroup};
use zenro_contract::pull_request_list::PrListRow;

use crate::git::pr_read::summarize_checks;
use crate::pull_request::assess::{Facts, Viewer, group, reason};
use crate::pull_request::gh::{JSON_CAP, read_text};
use crate::pull_request::json::{Author, author_name, unreadable};
use crate::pull_request::text::clean;
use crate::pull_request::view::{mergeable_of, repo_of_url, review_of};

const FIELDS: &str = "number,url,title,author,headRefName,baseRefName,isDraft,statusCheckRollup,reviewDecision,reviewRequests,mergeable,additions,deletions,updatedAt";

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
    #[serde(default)]
    mergeable: Option<String>,
    additions: Option<u32>,
    deletions: Option<u32>,
    #[serde(rename = "updatedAt")]
    updated_at: String,
}

/* a team has no login */
#[derive(Deserialize)]
struct Requested {
    #[serde(default)]
    login: Option<String>,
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

pub async fn read_repo(dir: &Path) -> Result<String, PrFailure> {
    let args = [
        "repo",
        "view",
        "--json",
        "nameWithOwner",
        "-q",
        ".nameWithOwner",
    ];
    let text = read_text(dir, &args, 4096).await?;

    Ok(text.trim().to_owned())
}

pub async fn read_rows(dir: &Path, limit: usize) -> Result<Vec<Value>, PrFailure> {
    let limit_text = limit.to_string();
    let args = [
        "pr",
        "list",
        "--state",
        "open",
        "--limit",
        &limit_text,
        "--json",
        FIELDS,
    ];
    let text = read_text(dir, &args, JSON_CAP).await?;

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
    let asked = raw
        .requests
        .iter()
        .any(|request| request.login.as_deref() == Some(login));
    let facts = Facts {
        open: true,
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
