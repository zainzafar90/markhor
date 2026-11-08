use std::future::Future;
use std::time::Duration;

use markhor_contract::worktree_cleanup::CleanupRequest;
use tokio::sync::watch;

use crate::worktree::cleanup_run::run_cleanup;
use crate::worktree::ctx::WorktreeCtx;

pub async fn maintain_worktrees(ctx: WorktreeCtx, shutdown: watch::Receiver<bool>) {
    every_interval(shutdown, cleanup_interval(), || async {
        let request = CleanupRequest {
            ids: None,
            project_id: None,
            dry_run: false,
        };

        if let Err(error) = run_cleanup(&ctx, request).await {
            tracing::warn!(%error, "background worktree cleanup failed");
        }
    })
    .await;
}

async fn every_interval<F, Fut>(mut shutdown: watch::Receiver<bool>, interval: Duration, tick: F)
where
    F: Fn() -> Fut,
    Fut: Future<Output = ()>,
{
    loop {
        if *shutdown.borrow() {
            return;
        }

        tick().await;

        tokio::select! {
            _ = tokio::time::sleep(interval) => {}
            _ = shutdown.changed() => return,
        }
    }
}

pub fn cleanup_interval() -> Duration {
    Duration::from_secs(21_600)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[test]
    fn full_cleanup_waits_at_least_six_hours() {
        assert!(super::cleanup_interval() >= std::time::Duration::from_secs(21_600));
    }

    #[tokio::test(start_paused = true)]
    async fn cleanup_runs_at_start_then_once_per_interval_until_shutdown() {
        let runs = Arc::new(AtomicUsize::new(0));
        let (stop, shutdown) = watch::channel(false);
        let counter = runs.clone();
        let task = tokio::spawn(every_interval(shutdown, cleanup_interval(), move || {
            let counter = counter.clone();

            async move {
                counter.fetch_add(1, Ordering::SeqCst);
            }
        }));

        tokio::time::sleep(Duration::from_secs(1)).await;
        assert_eq!(runs.load(Ordering::SeqCst), 1);

        tokio::time::sleep(cleanup_interval() - Duration::from_secs(2)).await;
        assert_eq!(runs.load(Ordering::SeqCst), 1);

        tokio::time::sleep(Duration::from_secs(2)).await;
        assert_eq!(runs.load(Ordering::SeqCst), 2);

        stop.send(true).unwrap();
        task.await.unwrap();
        assert_eq!(runs.load(Ordering::SeqCst), 2);
    }
}
