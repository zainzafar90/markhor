use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::snapshot::CaptureFail;
use crate::checkpoint::snapshot_scope::limit;

/* cap on tracked changes written to scratch */
pub const MAX_TRACKED_BYTES: u64 = 1024 * 1024 * 1024;

/* git writes before budgets check; size them first */
pub async fn guard_tracked(
    env: &GitEnv,
    root: &Path,
    budget: u64,
    prefix: Option<&str>,
    deadline: Deadline,
) -> Result<(), CaptureFail> {
    let mut args = vec!["--literal-pathspecs", "diff-files", "--name-only", "-z"];

    args.extend(limit(prefix));

    let names = env.ok(&args, None, deadline).await?;
    let root = root.to_path_buf();
    let total = tokio::task::spawn_blocking(move || changed_bytes(&root, &names, budget))
        .await
        .map_err(|error| CaptureFail::Failed(format!("size check failed: {error}")))?;

    if total > budget {
        return Err(CaptureFail::Failed(format!(
            "tracked changes are over {budget} bytes"
        )));
    }

    Ok(())
}

/* stops counting once past the budget */
fn changed_bytes(root: &Path, names: &[u8], budget: u64) -> u64 {
    let mut total = 0_u64;

    for name in names
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
    {
        let size = std::fs::symlink_metadata(root.join(OsStr::from_bytes(name)))
            .ok()
            .filter(std::fs::Metadata::is_file)
            .map_or(0, |meta| meta.len());

        total = total.saturating_add(size);

        if total > budget {
            break;
        }
    }

    total
}

#[cfg(test)]
mod tests {
    use std::process::Command;
    use std::time::Duration;

    use super::*;

    fn git(dir: &Path, args: &[&str]) {
        let done = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .status()
            .unwrap();

        assert!(done.success(), "git {args:?}");
    }

    fn changed_repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        git(root, &["init", "-q"]);
        std::fs::write(root.join("big.bin"), "x").unwrap();
        std::fs::write(root.join("small.txt"), "x").unwrap();
        git(root, &["add", "-A"]);
        git(root, &["commit", "-q", "-m", "first"]);
        std::fs::write(root.join("big.bin"), vec![b'y'; 3000]).unwrap();
        std::fs::write(root.join("small.txt"), "changed").unwrap();

        dir
    }

    #[tokio::test]
    async fn tracked_changes_over_the_budget_stop_the_read_before_git_writes_them() {
        let dir = changed_repo();
        let root = dir.path();
        let env = GitEnv::new(&root.join(".git"), root, &root.join(".git/index"));
        let deadline = Deadline::after(Duration::from_secs(10));

        assert!(
            guard_tracked(&env, root, 1000, None, deadline)
                .await
                .is_err()
        );
        assert!(
            guard_tracked(&env, root, 10_000, None, deadline)
                .await
                .is_ok()
        );
    }

    #[test]
    fn counting_stops_once_past_the_budget() {
        let dir = tempfile::tempdir().unwrap();

        for name in ["a", "b", "c"] {
            std::fs::write(dir.path().join(name), vec![0u8; 100]).unwrap();
        }

        let names = b"a\0b\0c\0missing\0";

        assert_eq!(changed_bytes(dir.path(), names, 1000), 300);
        assert_eq!(changed_bytes(dir.path(), names, 150), 200);
    }
}
