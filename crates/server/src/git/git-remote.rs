use std::path::Path;

use crate::git::command::{READ_STEP, Tool, run};
use crate::git::repo::{branch_exists, git};
use crate::op_error::OpError;

/* the branch's own remote, else the only one */
pub async fn push_remote(dir: &Path, branch: &str) -> Result<Option<String>, OpError> {
    for key in ["pushRemote", "remote"] {
        let name = config_value(dir, &format!("branch.{branch}.{key}")).await;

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

pub async fn remote_url(dir: &Path, remote: &str) -> Result<Option<String>, OpError> {
    let args = ["remote", "get-url", remote];
    let output = run(Tool::Git, dir, &args, READ_STEP).await?;

    Ok(output.success.then(|| output.stdout.trim().to_owned()))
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

async fn config_value(dir: &Path, key: &str) -> Option<String> {
    let output = run(Tool::Git, dir, &["config", "--get", key], READ_STEP)
        .await
        .ok()?;
    let value = output.stdout.trim().to_owned();

    (output.success && !value.is_empty()).then_some(value)
}
