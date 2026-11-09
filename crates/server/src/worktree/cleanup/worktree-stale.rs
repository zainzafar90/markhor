use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use markhor_contract::worktree::Worktree;

use crate::git::repo::git;
use crate::worktree::walk::walk;

const WALK_CAP: Duration = Duration::from_secs(2);
const HEAVY: [&str; 6] = ["node_modules", "target", ".git", "dist", "build", ".next"];

/* 2 s cap; huge trees may read stale */
pub fn newest_file_change(root: &Path) -> SystemTime {
    let mut newest = std::fs::metadata(root)
        .and_then(|meta| meta.modified())
        .unwrap_or(UNIX_EPOCH);

    walk(
        root,
        Instant::now() + WALK_CAP,
        |name| HEAVY.contains(&name),
        |meta| {
            if let Ok(time) = meta.modified() {
                newest = newest.max(time);
            }
        },
    );

    newest
}

async fn last_commit(worktree: &Worktree) -> SystemTime {
    let args = ["log", "-1", "--format=%ct", &worktree.branch];
    let seconds = git(Path::new(&worktree.path), &args)
        .await
        .ok()
        .and_then(|text| text.trim().parse::<u64>().ok())
        .unwrap_or(0);

    UNIX_EPOCH + Duration::from_secs(seconds)
}

/* no commits or file changes since cutoff */
pub async fn idle_for(worktree: &Worktree) -> Option<Duration> {
    let root = worktree.path.clone();
    let files = tokio::task::spawn_blocking(move || newest_file_change(Path::new(&root)))
        .await
        .ok()?;
    let newest = files.max(last_commit(worktree).await);

    SystemTime::now().duration_since(newest).ok()
}

pub fn idle_enough(idle: Option<Duration>, days: u32) -> bool {
    idle.is_some_and(|idle| idle >= Duration::from_secs(u64::from(days) * 86_400))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_needs_a_known_age_at_least_the_limit() {
        let week = Some(Duration::from_secs(7 * 86_400));

        assert!(idle_enough(week, 7));
        assert!(!idle_enough(week, 8));
        assert!(!idle_enough(None, 1));
    }
}
