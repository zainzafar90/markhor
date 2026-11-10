/* ported from T3 Code (MIT): packages/source-control-gitlab/src/shared/definition.ts, gitLabMergeRequestJson.ts */
use markhor_contract::git_status::PrState;
use markhor_contract::pull_request_detail::PrHeader;
use markhor_contract::pull_request_facts::{Mergeable, PrFailure, PrGroup};
use markhor_contract::pull_request_list::{PrListFilter, PrListRow, PrListState};
use serde::Deserialize;

use crate::git::remote_url::host_and_path;
use crate::pull_request::json::unreadable;
use crate::pull_request::text::clean;

const BODY_CAP: usize = 64 * 1024;

fn plain(part: &str) -> bool {
    !part.is_empty()
        && !part.starts_with('.')
        && part
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

/* gitlab.com or a gitlab.* self-managed host */
pub fn host_ok(host: &str) -> bool {
    let host = host.to_ascii_lowercase();

    host.split('.').all(plain) && host.starts_with("gitlab.")
}

/* group/subgroup/project, every part plain */
pub fn project_of_remote(url: &str) -> Option<String> {
    let (host, path) = host_and_path(url.trim())?;
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);

    (host_ok(host) && path.contains('/') && path.split('/').all(plain)).then(|| path.to_owned())
}

pub fn list_args(project: &str, filter: &PrListFilter, limit: usize) -> Vec<String> {
    let mut args = ["mr", "list", "--repo", project, "-F", "json", "--per-page"]
        .map(str::to_owned)
        .to_vec();

    args.push(limit.to_string());

    match filter.state {
        PrListState::Open => {}
        PrListState::Closed => args.push("--closed".to_owned()),
        PrListState::Merged => args.push("--merged".to_owned()),
    }

    if let Some(label) = filter.label.as_deref().filter(|label| !label.is_empty()) {
        args.push(format!("--label={label}"));
    }

    args
}

pub fn view_args(project: &str, number: u64) -> Vec<String> {
    ["mr", "view"]
        .map(str::to_owned)
        .into_iter()
        .chain([number.to_string(), "--repo".to_owned(), project.to_owned()])
        .chain(["-F".to_owned(), "json".to_owned()])
        .collect()
}

#[derive(Deserialize)]
struct User {
    username: String,
}

#[derive(Deserialize)]
struct Raw {
    iid: u64,
    title: String,
    web_url: String,
    #[serde(default)]
    description: Option<String>,
    author: Option<User>,
    source_branch: String,
    target_branch: String,
    #[serde(default)]
    sha: Option<String>,
    state: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    has_conflicts: Option<bool>,
    #[serde(default)]
    merge_when_pipeline_succeeds: bool,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    reviewers: Vec<User>,
    #[serde(default)]
    changes_count: Option<String>,
    updated_at: String,
}

/* locked is a merge in flight */
fn state_of(raw: &Raw) -> PrState {
    match raw.state.as_str() {
        "merged" => PrState::Merged,
        "closed" => PrState::Closed,
        _ if raw.draft => PrState::Draft,
        _ => PrState::Open,
    }
}

fn parse(text: &str) -> Result<Raw, PrFailure> {
    serde_json::from_str(text).map_err(|error| unreadable("mr json", error))
}

fn author_of(raw: &Raw) -> String {
    raw.author
        .as_ref()
        .map_or_else(|| "ghost".to_owned(), |user| user.username.clone())
}

fn row_of(raw: Raw) -> PrListRow {
    PrListRow {
        number: raw.iid,
        author: author_of(&raw),
        state: state_of(&raw),
        draft: raw.draft,
        url: raw.web_url,
        title: raw.title,
        head_branch: raw.source_branch,
        base_branch: raw.target_branch,
        labels: raw.labels,
        checks: None,
        review: None,
        additions: None,
        deletions: None,
        updated_at: raw.updated_at,
        group: PrGroup::Others,
        reason: None,
    }
}

pub fn rows_of(text: &str) -> Result<Vec<PrListRow>, PrFailure> {
    let raws: Vec<Raw> =
        serde_json::from_str(text).map_err(|error| unreadable("mr list", error))?;

    Ok(raws.into_iter().map(row_of).collect())
}

/* "1000+" past gitlab's counting limit */
fn changed_files(raw: &Raw) -> Option<u32> {
    raw.changes_count
        .as_deref()?
        .trim_end_matches('+')
        .parse()
        .ok()
}

pub fn header_of(text: &str, project: &str) -> Result<PrHeader, PrFailure> {
    let raw = parse(text)?;
    let (body, body_cut) = clean(raw.description.as_deref().unwrap_or_default(), BODY_CAP);
    let mergeable = match raw.has_conflicts {
        Some(true) => Mergeable::Conflicting,
        Some(false) => Mergeable::Clean,
        None => Mergeable::Unknown,
    };

    Ok(PrHeader {
        repo: project.to_owned(),
        number: raw.iid,
        author: author_of(&raw),
        state: state_of(&raw),
        changed_files: changed_files(&raw),
        reviewers: raw
            .reviewers
            .iter()
            .map(|user| user.username.clone())
            .collect(),
        head_sha: raw.sha.unwrap_or_default(),
        auto_merge: raw.merge_when_pipeline_succeeds,
        url: raw.web_url,
        title: raw.title,
        body,
        body_cut,
        head_branch: raw.source_branch,
        base_branch: raw.target_branch,
        review: None,
        mergeable,
        labels: raw.labels,
        review_teams: Vec::new(),
        additions: None,
        deletions: None,
        updated_at: raw.updated_at,
        reason: None,
    })
}
