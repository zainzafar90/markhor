use std::path::Path;

use crate::git::action_run::refuse;
use crate::git::command::{READ_STEP, Tool, run};
use crate::git::gh_host::{configured_host_ok, pin};
use crate::git::remote_url::host_and_path;
use crate::git::repo::{branch_exists, git};
use crate::op_error::OpError;

/* the branch's own remote, else the only one */
pub async fn push_remote(dir: &Path, branch: &str) -> Result<Option<String>, OpError> {
    for key in [
        format!("branch.{branch}.pushRemote"),
        "remote.pushDefault".to_owned(),
        format!("branch.{branch}.remote"),
    ] {
        let name = config_value(dir, &key).await?;

        if let Some(name) = name.filter(|name| name != ".") {
            return Ok(Some(name));
        }
    }

    let listed = git(dir, &["remote"]).await?;
    let remotes: Vec<&str> = listed.lines().filter(|line| !line.is_empty()).collect();

    match remotes.as_slice() {
        [] => Ok(None),
        [only] => Ok(Some((*only).to_owned())),
        _ => Err(OpError::invalid(
            "this repository has several remotes and the branch tracks none; set an upstream first",
        )),
    }
}

/* `pushed` is push_remote for this branch, already resolved */
pub async fn fetch_remote(
    dir: &Path,
    branch: &str,
    pushed: Option<String>,
) -> Result<Option<String>, OpError> {
    let tracked = config_value(dir, &format!("branch.{branch}.remote")).await?;

    /* "." tracks a local branch; nothing to fetch */
    if let Some(remote) = tracked.filter(|name| name != ".") {
        return Ok(Some(remote));
    }

    Ok(pushed)
}

/* only GitHub remotes have PRs */
pub async fn is_github_remote(dir: &Path, remote: &str) -> Result<bool, OpError> {
    let args = ["remote", "get-url", "--", remote];
    let output = run(Tool::Git, dir, &args, READ_STEP).await?;

    if !output.success {
        return Err(refuse(Tool::Git, dir, &args, &output).await);
    }

    let url = output.stdout.trim();
    let Some((host, _)) = host_and_path(url).filter(|(host, _)| configured_host_ok(host)) else {
        return Ok(false);
    };

    pin(dir, host);

    Ok(true)
}

/* the remote's HEAD, else main or master */
pub async fn default_branch(dir: &Path, remote: Option<&str>) -> Result<Option<String>, OpError> {
    if let Some(remote) = remote {
        let head = format!("refs/remotes/{remote}/HEAD");
        let args = ["symbolic-ref", "--short", "-q", &head];
        let output = run(Tool::Git, dir, &args, READ_STEP).await?;
        let prefix = format!("{remote}/");

        if let Some(name) = output
            .stdout
            .trim()
            .strip_prefix(&prefix)
            .filter(|_| output.success)
        {
            return Ok(Some(name.to_owned()));
        }
    }

    for name in ["main", "master"] {
        if branch_exists(dir, name).await? {
            return Ok(Some(name.to_owned()));
        }
    }

    Ok(None)
}

async fn config_value(dir: &Path, key: &str) -> Result<Option<String>, OpError> {
    let args = ["config", "--get", key];
    let output = run(Tool::Git, dir, &args, READ_STEP).await?;

    if output.code == Some(1) && output.stderr.is_empty() {
        return Ok(None);
    }

    if !output.success {
        return Err(refuse(Tool::Git, dir, &args, &output).await);
    }

    let value = output.stdout.trim();

    Ok((!value.is_empty()).then(|| value.to_owned()))
}
