use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use tokio::time::{Instant, sleep};

const LOCK_NAME: &str = ".oauth_refresh.lock";
/* a holder touches its lock every 5s */
const LIVE_WINDOW: Duration = Duration::from_secs(20);
/* the refresh request times out at 30s */
const SETTLE_MAX: Duration = Duration::from_secs(40);
const POLL: Duration = Duration::from_millis(150);

/* claude's single-use login refresh, in flight */
#[derive(Debug, Clone, Default)]
pub struct RefreshLock {
    path: Option<Arc<PathBuf>>,
}

impl RefreshLock {
    pub fn in_config(config_root: Option<&Path>) -> Self {
        Self {
            path: config_root.map(|root| Arc::new(root.join(LOCK_NAME))),
        }
    }

    fn held(&self) -> bool {
        self.path
            .as_deref()
            .and_then(|path| lock_age(path))
            .is_some_and(|age| age < LIVE_WINDOW)
    }

    /* a signal or EOF mid-refresh signs out */
    pub async fn settle(&self) {
        self.settle_within(SETTLE_MAX).await;
    }

    async fn settle_within(&self, max: Duration) {
        let deadline = Instant::now() + max;

        while self.held() {
            if Instant::now() >= deadline {
                tracing::warn!("claude login refresh still running; stopping anyway");

                return;
            }

            sleep(POLL).await;
        }
    }
}

fn lock_age(path: &Path) -> Option<Duration> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;

    Some(
        SystemTime::now()
            .duration_since(modified)
            .unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_held_lock_delays_the_stop_until_the_refresh_saves() {
        let root = tempfile::TempDir::new().unwrap();
        let lock = RefreshLock::in_config(Some(root.path()));
        let path = root.path().join(LOCK_NAME);

        std::fs::create_dir(&path).unwrap();

        let started = Instant::now();
        let release = tokio::spawn(async move {
            sleep(Duration::from_millis(400)).await;
            std::fs::remove_dir(path).unwrap();
        });

        lock.settle_within(Duration::from_secs(5)).await;
        release.await.unwrap();

        assert!(started.elapsed() >= Duration::from_millis(400));
    }

    #[tokio::test]
    async fn a_stale_lock_whose_holder_died_holds_nothing_up() {
        let root = tempfile::TempDir::new().unwrap();
        let path = root.path().join(LOCK_NAME);
        let stale = SystemTime::now() - Duration::from_secs(60);

        std::fs::File::create(&path)
            .unwrap()
            .set_modified(stale)
            .unwrap();

        let lock = RefreshLock::in_config(Some(root.path()));

        assert!(!lock.held());
        assert!(!RefreshLock::in_config(None).held());
    }

    #[tokio::test]
    async fn a_refresh_that_never_ends_waits_only_the_bound() {
        let root = tempfile::TempDir::new().unwrap();
        let lock = RefreshLock::in_config(Some(root.path()));

        std::fs::create_dir(root.path().join(LOCK_NAME)).unwrap();

        let started = Instant::now();

        lock.settle_within(Duration::from_millis(300)).await;

        assert!(started.elapsed() < Duration::from_secs(2));
    }
}
