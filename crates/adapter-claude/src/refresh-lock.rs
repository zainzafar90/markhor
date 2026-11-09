use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, SystemTime};

use tokio::time::{sleep, timeout};

use crate::transcript::default_config_root;

const LOCK_NAME: &str = ".oauth_refresh.lock";
const SECURE_STORAGE_ENV: &str = "CLAUDE_SECURESTORAGE_CONFIG_DIR";
/* a holder touches its lock every 5s */
const LIVE_WINDOW: Duration = Duration::from_secs(20);
/* the refresh request times out at 30s */
pub(crate) const SETTLE_MAX: Duration = Duration::from_secs(40);
const POLL: Duration = Duration::from_millis(150);

/* claude's single-use login refresh, in flight */
#[derive(Debug, Clone, Default)]
pub struct RefreshLock {
    root: Option<Arc<RefreshDirectory>>,
    /* a held child's task owns the group kill */
    pub(crate) retained: Arc<AtomicBool>,
}

#[derive(Debug)]
struct RefreshDirectory {
    path: PathBuf,
    #[cfg(test)]
    metadata_delay: Option<Duration>,
}

impl RefreshLock {
    pub fn in_config(config_root: Option<&Path>) -> Self {
        let secure = std::env::var_os(SECURE_STORAGE_ENV);
        let root = refresh_root(secure, std::env::var_os("HOME"), config_root);

        Self {
            retained: Arc::default(),
            root: root.map(|path| {
                Arc::new(RefreshDirectory {
                    path,
                    #[cfg(test)]
                    metadata_delay: None,
                })
            }),
        }
    }

    fn held(&self) -> bool {
        let Some(directory) = self.root.as_deref() else {
            return false;
        };
        let root = &directory.path;

        #[cfg(test)]
        if let Some(delay) = directory.metadata_delay {
            std::thread::sleep(delay);
        }

        let real = match std::fs::canonicalize(root) {
            Ok(real) => real,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => root.to_path_buf(),
            Err(error) => {
                tracing::warn!(%error, "cannot resolve claude refresh directory");

                return true;
            }
        };
        let mut legacy = real.into_os_string();

        legacy.push(".lock");

        [root.join(LOCK_NAME), PathBuf::from(legacy)]
            .iter()
            .any(|path| lock_age(path).is_some_and(|age| age < LIVE_WINDOW))
    }

    /* a signal or EOF mid-refresh signs out */
    pub async fn settle(&self) {
        self.settle_within(SETTLE_MAX).await;
    }

    async fn settle_within(&self, max: Duration) {
        if timeout(max, self.wait_for_refresh()).await.is_err() {
            tracing::warn!("claude login refresh still running; stopping anyway");
        }
    }

    async fn wait_for_refresh(&self) {
        loop {
            let refresh = self.clone();

            match tokio::task::spawn_blocking(move || refresh.held()).await {
                Ok(false) => return,
                Ok(true) => {}
                Err(error) => {
                    tracing::warn!(%error, "cannot inspect claude refresh lock");
                }
            }

            sleep(POLL).await;
        }
    }
}

/* the lock sits beside claude's credentials */
fn refresh_root(
    secure_storage: Option<OsString>,
    home: Option<OsString>,
    config_root: Option<&Path>,
) -> Option<PathBuf> {
    match secure_storage {
        Some(dir) => default_config_root(Some(dir), home),
        None => config_root.map(Path::to_path_buf),
    }
}

fn lock_age(path: &Path) -> Option<Duration> {
    let modified = match std::fs::metadata(path).and_then(|metadata| metadata.modified()) {
        Ok(modified) => modified,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            tracing::warn!(%error, "cannot read claude refresh lock age");

            return Some(Duration::ZERO);
        }
    };

    Some(
        SystemTime::now()
            .duration_since(modified)
            .unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Instant;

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

#[cfg(test)]
#[path = "refresh-lock-path-tests.rs"]
mod path_tests;

#[cfg(test)]
#[path = "refresh-lock-deadline-tests.rs"]
mod deadline_tests;

#[path = "refresh-lock-defer.rs"]
mod defer;
