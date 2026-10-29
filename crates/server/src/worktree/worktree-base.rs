use std::path::Path;

use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree_base::BaseFetch;

use crate::git::command::{FETCH_STEP, Tool, ToolError, run};
use crate::git::repo::{branch_exists, commit_of, current_branch, require_repo};
use crate::op_error::OpError;
use crate::worktree::base_fallback::local_fallback;

/* name is what gets recorded as base_branch */
pub struct ResolvedBase {
    pub name: String,
    pub commit: String,
    pub fetch: Option<BaseFetch>,
}

/* no request: the checked-out branch at HEAD, no fetch */
pub async fn resolve_base(
    project: &Path,
    requested: Option<&str>,
) -> Result<ResolvedBase, OpError> {
    require_repo(project).await?;

    let Some(name) = requested.map(str::trim).filter(|name| !name.is_empty()) else {
        return head_base(project).await;
    };

    if name.starts_with('-') || name.contains(['\0', ' ']) {
        return Err(OpError::invalid("that base is not a branch or commit"));
    }

    if let Some((remote, branch)) = remote_split(project, name).await? {
        return remote_base(project, name, &remote, &branch).await;
    }

    if branch_exists(project, name).await? {
        return local_base(project, name).await;
    }

    match commit_of(project, name).await {
        Ok(commit) => Ok(ResolvedBase {
            name: commit.clone(),
            commit,
            fetch: Some(BaseFetch::NoUpstream),
        }),
        Err(_) => Err(OpError::rejected(
            ErrorCode::Invalid,
            format!("{name:.60} is not a branch or commit here"),
        )),
    }
}

async fn head_base(project: &Path) -> Result<ResolvedBase, OpError> {
    let Some(name) = current_branch(project).await? else {
        return Err(OpError::invalid(
            "the project has a detached HEAD; pick a base branch or commit",
        ));
    };

    Ok(ResolvedBase {
        name,
        commit: commit_of(project, "HEAD").await?,
        fetch: None,
    })
}

/* origin/main -> (origin, main), only for a real tracking ref */
async fn remote_split(project: &Path, name: &str) -> Result<Option<(String, String)>, OpError> {
    let Some((remote, branch)) = name.split_once('/') else {
        return Ok(None);
    };
    let tracking = format!("refs/remotes/{name}");
    let known = run(
        Tool::Git,
        project,
        &["show-ref", "--verify", "-q", &tracking],
        FETCH_STEP,
    )
    .await?;

    Ok(known
        .success
        .then(|| (remote.to_owned(), branch.to_owned())))
}

async fn remote_base(
    project: &Path,
    name: &str,
    remote: &str,
    branch: &str,
) -> Result<ResolvedBase, OpError> {
    let fetch = fetch_branch(project, remote, branch).await;

    if !matches!(fetch, BaseFetch::Fetched) {
        return local_fallback(project, branch, fetch).await;
    }

    let commit = commit_of(project, &format!("refs/remotes/{name}")).await?;

    Ok(ResolvedBase {
        name: name.to_owned(),
        commit,
        fetch: Some(fetch),
    })
}

/* the remote tip when it is ahead; the local tip when it holds more */
async fn local_base(project: &Path, name: &str) -> Result<ResolvedBase, OpError> {
    let local = commit_of(project, &format!("refs/heads/{name}")).await?;
    let upstream = upstream_of(project, name).await?;
    let Some((remote, branch)) = upstream else {
        return Ok(ResolvedBase {
            name: name.to_owned(),
            commit: local,
            fetch: Some(BaseFetch::NoUpstream),
        });
    };
    let fetch = fetch_branch(project, &remote, &branch).await;

    if !matches!(fetch, BaseFetch::Fetched) {
        return Ok(ResolvedBase {
            name: name.to_owned(),
            commit: local,
            fetch: Some(fetch),
        });
    }

    let tip = commit_of(project, &format!("refs/remotes/{remote}/{branch}")).await?;
    let behind = is_ancestor(project, &local, &tip).await?;

    Ok(ResolvedBase {
        name: name.to_owned(),
        commit: if behind { tip } else { local },
        fetch: Some(fetch),
    })
}

async fn upstream_of(project: &Path, branch: &str) -> Result<Option<(String, String)>, OpError> {
    let remote = config(project, &format!("branch.{branch}.remote")).await?;
    let merge = config(project, &format!("branch.{branch}.merge")).await?;

    Ok(match (remote, merge) {
        (Some(remote), Some(merge)) if remote != "." => merge
            .strip_prefix("refs/heads/")
            .map(|branch| (remote, branch.to_owned())),
        _ => None,
    })
}

async fn config(project: &Path, key: &str) -> Result<Option<String>, OpError> {
    let output = run(Tool::Git, project, &["config", "--get", key], FETCH_STEP).await?;

    Ok(output
        .success
        .then(|| output.stdout.trim().to_owned())
        .filter(|text| !text.is_empty()))
}

async fn is_ancestor(project: &Path, older: &str, newer: &str) -> Result<bool, OpError> {
    let output = run(
        Tool::Git,
        project,
        &["merge-base", "--is-ancestor", older, newer],
        FETCH_STEP,
    )
    .await?;

    Ok(output.success)
}

/* one ref, explicit refspec, so the tracking ref is never stale on Fetched */
async fn fetch_branch(project: &Path, remote: &str, branch: &str) -> BaseFetch {
    let refspec = format!("+refs/heads/{branch}:refs/remotes/{remote}/{branch}");
    let args = ["fetch", "--no-tags", "--quiet", remote, &refspec];

    match run(Tool::Git, project, &args, FETCH_STEP).await {
        Ok(output) if output.success => BaseFetch::Fetched,
        Ok(output) if output.stderr.contains("couldn't find remote ref") => BaseFetch::FellBack {
            reason: format!("{branch} no longer exists on {remote}; used the local copy"),
        },
        Ok(_) => BaseFetch::FellBack {
            reason: format!("could not reach {remote}; used the local copy"),
        },
        Err(ToolError::Timeout(_)) => BaseFetch::FellBack {
            reason: format!("fetching {remote} timed out; used the local copy"),
        },
        Err(error) => BaseFetch::FellBack {
            reason: format!("fetch failed ({error}); used the local copy"),
        },
    }
}
