use std::path::Path;

use markhor_contract::git_action::{GitMergeOptions, MergeMethod};
use markhor_contract::reply::ErrorCode;
use rusqlite::{OptionalExtension, params};
use serde_json::Value;

use crate::git::action_run::step;
use crate::git::command::Tool;
use crate::git::merge_setting::preferred;
use crate::op_error::OpError;
use crate::store::handle::Store;

/* GitHub's own order */
const ORDER: [(MergeMethod, &str); 3] = [
    (MergeMethod::Merge, "mergeCommitAllowed"),
    (MergeMethod::Squash, "squashMergeAllowed"),
    (MergeMethod::Rebase, "rebaseMergeAllowed"),
];
const FIELDS: &str = "nameWithOwner,mergeCommitAllowed,squashMergeAllowed,rebaseMergeAllowed";

pub struct RepoMethods {
    pub repo: String,
    pub allowed: Vec<MergeMethod>,
}

pub fn flag(method: MergeMethod) -> &'static str {
    match method {
        MergeMethod::Merge => "--merge",
        MergeMethod::Squash => "--squash",
        MergeMethod::Rebase => "--rebase",
    }
}

fn name(method: MergeMethod) -> &'static str {
    match method {
        MergeMethod::Merge => "merge",
        MergeMethod::Squash => "squash",
        MergeMethod::Rebase => "rebase",
    }
}

fn from_name(text: &str) -> Result<MergeMethod, OpError> {
    ORDER
        .iter()
        .map(|(method, _)| *method)
        .find(|method| name(*method) == text)
        .ok_or_else(|| OpError::Persistence(format!("stored merge method {text} is unknown")))
}

pub fn parse_repo(text: &str) -> Result<RepoMethods, OpError> {
    let value: Value = serde_json::from_str(text).map_err(|error| {
        OpError::rejected(ErrorCode::GitFailed, format!("gh repo view: {error}"))
    })?;
    let repo = value["nameWithOwner"]
        .as_str()
        .filter(|repo| !repo.is_empty())
        .ok_or_else(|| OpError::rejected(ErrorCode::GitFailed, "gh repo view named no repo"))?;
    let allowed: Vec<MergeMethod> = ORDER
        .iter()
        .filter(|(_, key)| value[*key].as_bool() == Some(true))
        .map(|(method, _)| *method)
        .collect();

    if allowed.is_empty() {
        return Err(OpError::invalid(format!("{repo} allows no merge method")));
    }

    Ok(RepoMethods {
        repo: repo.to_owned(),
        allowed,
    })
}

/* last used if allowed, else squash, else first */
pub fn default_method(allowed: &[MergeMethod], last: Option<MergeMethod>) -> Option<MergeMethod> {
    let remembered = last.filter(|method| allowed.contains(method));

    remembered
        .or_else(|| {
            allowed
                .contains(&MergeMethod::Squash)
                .then_some(MergeMethod::Squash)
        })
        .or_else(|| allowed.first().copied())
}

/* named method must be allowed; none means default */
pub fn choose(
    allowed: &[MergeMethod],
    asked: Option<MergeMethod>,
    last: Option<MergeMethod>,
) -> Result<MergeMethod, OpError> {
    if let Some(method) = asked {
        if allowed.contains(&method) {
            return Ok(method);
        }

        return Err(OpError::invalid(format!(
            "this repo no longer allows {} merges",
            name(method)
        )));
    }

    default_method(allowed, last)
        .ok_or_else(|| OpError::invalid("this repo allows no merge method"))
}

pub async fn read_repo(dir: &Path, repo: &str) -> Result<RepoMethods, OpError> {
    let out = step(Tool::Gh, dir, &["repo", "view", repo, "--json", FIELDS]).await?;
    let methods = parse_repo(&out.stdout)?;

    if !methods.repo.eq_ignore_ascii_case(repo) {
        return Err(OpError::rejected(
            ErrorCode::GitFailed,
            "gh answered for another repository",
        ));
    }

    Ok(methods)
}

pub async fn last_used(store: &Store, repo: &str) -> Result<Option<MergeMethod>, OpError> {
    let repo = repo.to_owned();
    let stored = store
        .read(move |conn| {
            Ok(conn
                .query_row(
                    "SELECT method FROM repo_merge_methods WHERE repo = ?1",
                    [repo],
                    |row| row.get::<_, String>(0),
                )
                .optional()?)
        })
        .await?;

    stored.as_deref().map(from_name).transpose()
}

pub async fn remember(store: &Store, repo: &str, method: MergeMethod) -> Result<(), OpError> {
    let repo = repo.to_owned();

    store
        .write(move |tx| {
            tx.execute(
                "INSERT INTO repo_merge_methods (repo, method) VALUES (?1, ?2)
                 ON CONFLICT (repo) DO UPDATE SET method = excluded.method",
                params![repo, name(method)],
            )?;

            Ok(())
        })
        .await
}

pub async fn options_for(
    store: &Store,
    dir: &Path,
    repo: &str,
    project: Option<MergeMethod>,
) -> Result<GitMergeOptions, OpError> {
    let repo = read_repo(dir, repo).await?;
    let last = last_used(store, &repo.repo).await?;
    let default = choose(&repo.allowed, None, preferred(&repo.allowed, project, last))?;

    Ok(GitMergeOptions {
        allowed: repo.allowed,
        default,
    })
}

#[cfg(test)]
#[path = "git-merge-method-tests.rs"]
mod tests;
