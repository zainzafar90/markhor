use std::path::Path;

use zenro_contract::ids::EnvironmentId;
use zenro_contract::worktree_base::{BaseCandidate, BaseKind, BaseList};

use crate::git::remote::default_branch;
use crate::git::repo::{current_branch, git, require_repo};
use crate::op_error::OpError;

const FORMAT: &str = "--format=%(refname)%09%(objectname:short=12)";

/* three git reads at once; local branches first, then remote */
pub async fn list_bases(project: &Path, env: EnvironmentId) -> Result<BaseList, OpError> {
    require_repo(project).await?;

    let (refs, current, remote) = tokio::join!(
        git(
            project,
            &["for-each-ref", FORMAT, "refs/heads", "refs/remotes"]
        ),
        current_branch(project),
        git(project, &["remote"]),
    );
    let current = current?;
    let remote = remote?.lines().next().map(str::to_owned);
    let default = default_branch(project, remote.as_deref()).await?;
    let mut bases: Vec<BaseCandidate> = refs?
        .lines()
        .filter_map(|line| candidate(line, current.as_deref(), default.as_deref()))
        .collect();

    bases.sort_by(|a, b| {
        (a.kind as u8, !a.current, !a.is_default, &a.name).cmp(&(
            b.kind as u8,
            !b.current,
            !b.is_default,
            &b.name,
        ))
    });

    Ok(BaseList {
        environment_id: env,
        detached: current.is_none(),
        current,
        default_branch: default,
        bases,
    })
}

fn candidate(line: &str, current: Option<&str>, default: Option<&str>) -> Option<BaseCandidate> {
    let (full, commit) = line.split_once('\t')?;
    let (kind, name) = match full.strip_prefix("refs/heads/") {
        Some(name) => (BaseKind::Local, name),
        None => (BaseKind::Remote, full.strip_prefix("refs/remotes/")?),
    };

    if name.ends_with("/HEAD") {
        return None;
    }

    let short = name.split_once('/').map_or(name, |(_, rest)| rest);

    Some(BaseCandidate {
        name: name.to_owned(),
        kind,
        commit: commit.to_owned(),
        current: kind == BaseKind::Local && Some(name) == current,
        is_default: default == Some(if kind == BaseKind::Local { name } else { short }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_current_default_and_skips_remote_head() {
        let local = candidate("refs/heads/main\tabc", Some("main"), Some("main")).unwrap();
        let remote =
            candidate("refs/remotes/origin/main\tabc", Some("main"), Some("main")).unwrap();

        assert!(local.current && local.is_default);
        assert!(!remote.current && remote.is_default);
        assert!(candidate("refs/remotes/origin/HEAD\tabc", None, None).is_none());
    }
}
