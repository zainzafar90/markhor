use std::time::Duration;

use tokio::sync::watch;
use zenro_contract::worktree_cleanup::CleanupRequest;

use crate::worktree::cleanup_run::run_cleanup;
use crate::worktree::ctx::WorktreeCtx;

pub async fn maintain_worktrees(ctx: WorktreeCtx, mut shutdown: watch::Receiver<bool>) {
    loop {
        if *shutdown.borrow() {
            return;
        }

        let request = CleanupRequest {
            project_id: None,
            dry_run: false,
        };

        if let Err(error) = run_cleanup(&ctx, request).await {
            tracing::warn!(%error, "background worktree cleanup failed");
        }

        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(30)) => {}
            _ = shutdown.changed() => return,
        }
    }
}
