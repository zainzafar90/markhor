use std::path::Path;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::snapshot::{CaptureFail, Taken};

/* none at repo top */
pub fn folder_prefix(top: &Path, cwd: &Path) -> Result<Option<String>, CaptureFail> {
    let cwd = cwd.canonicalize().map_err(failed)?;
    let top = top.canonicalize().map_err(failed)?;
    let relative = cwd.strip_prefix(top).map_err(failed)?;

    if relative.as_os_str().is_empty() {
        return Ok(None);
    }

    relative
        .to_str()
        .map(|text| Some(text.to_owned()))
        .ok_or_else(|| failed("checkpoint folder is not utf-8"))
}

/* callers put --literal-pathspecs first */
pub fn limit(prefix: Option<&str>) -> Vec<&str> {
    prefix.map_or_else(Vec::new, |folder| vec!["--", folder])
}

pub async fn scope(
    env: &GitEnv,
    top: &Path,
    cwd: &Path,
    mut taken: Taken,
    deadline: Deadline,
) -> Result<Taken, CaptureFail> {
    let cwd = cwd.canonicalize().map_err(failed)?;

    taken.cwd = cwd
        .to_str()
        .ok_or_else(|| failed("checkpoint folder is not utf-8"))?
        .to_owned();

    let top = top.canonicalize().map_err(failed)?;
    let relative = cwd.strip_prefix(top).map_err(failed)?;

    if relative.as_os_str().is_empty() {
        return Ok(taken);
    }

    let prefix = relative
        .to_str()
        .ok_or_else(|| failed("checkpoint folder is not utf-8"))?;

    let out = env
        .ok(
            &[
                "--literal-pathspecs",
                "ls-tree",
                "-z",
                &taken.tree,
                "--",
                prefix,
            ],
            None,
            deadline,
        )
        .await?;

    let tree = if out.is_empty() {
        env.ok(&["mktree"], Some(Vec::new()), deadline).await?
    } else {
        let text = std::str::from_utf8(&out).map_err(failed)?;

        let oid = text
            .split_once('\t')
            .and_then(|(meta, _)| meta.strip_prefix("040000 tree "))
            .ok_or_else(|| failed("checkpoint folder is not a tree"))?;

        oid.as_bytes().to_vec()
    };

    taken.tree = String::from_utf8(tree).map_err(failed)?.trim().to_owned();
    let prefix = format!("{prefix}/");

    taken.skipped = taken
        .skipped
        .into_iter()
        .filter_map(|mut skip| {
            let path = skip.path.strip_prefix(&prefix)?.to_owned();

            skip.path = path;

            Some(skip)
        })
        .collect();

    Ok(taken)
}

fn failed(error: impl std::fmt::Display) -> CaptureFail {
    CaptureFail::Failed(error.to_string())
}
