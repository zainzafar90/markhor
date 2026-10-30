use std::time::Duration;

use markhor_contract::worktree_cleanup::CleanupRequest;
use tokio::sync::watch;

use crate::worktree::cleanup_run::run_cleanup;
use crate::worktree::ctx::WorktreeCtx;

pub async fn maintain_worktrees(ctx: WorktreeCtx, mut shutdown: watch::Receiver<bool>) {
    loop {
        if *shutdown.borrow() {
            return;
        }

        let request = CleanupRequest {
            ids: None,
            project_id: None,
            dry_run: false,
        };

        if let Err(error) = run_cleanup(&ctx, request).await {
            tracing::warn!(%error, "background worktree cleanup failed");
        }

        tokio::select! {
            _ = tokio::time::sleep(cleanup_interval()) => {}
            _ = shutdown.changed() => return,
        }
    }
}

pub fn cleanup_interval() -> Duration {
    Duration::from_secs(21_600)
}

#[cfg(test)]
mod tests {
    #[test]
    fn full_cleanup_waits_at_least_six_hours() {
        assert!(super::cleanup_interval() >= std::time::Duration::from_secs(21_600));
    }
}
