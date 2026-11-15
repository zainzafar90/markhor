use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::watch;

use crate::files::list::{Listing, list_folder};
use crate::op_error::OpError;
use crate::server_app::App;

pub const FRESH_FOR: Duration = Duration::from_secs(20);
const MAX_FOLDERS: usize = 32;

type Entry = (Instant, Arc<Listing>);

/* ponytail: concurrent misses both list; harmless */
#[derive(Default)]
pub struct FileCache {
    entries: Mutex<HashMap<PathBuf, Entry>>,
    filled: tokio::sync::Notify,
}

impl FileCache {
    pub async fn listing(&self, root: &Path) -> Result<Arc<Listing>, OpError> {
        if let Some(hit) = self.fresh(root, Instant::now()) {
            return Ok(hit);
        }

        self.refreshed(root).await
    }

    /* skips the cached listing and replaces it */
    pub async fn refreshed(&self, root: &Path) -> Result<Arc<Listing>, OpError> {
        let listing = Arc::new(list_folder(root).await?);

        self.keep(root, listing.clone(), Instant::now());

        Ok(listing)
    }

    fn fresh(&self, root: &Path, now: Instant) -> Option<Arc<Listing>> {
        let entries = self.entries.lock().ok()?;
        let (at, listing) = entries.get(root)?;

        (now.duration_since(*at) < FRESH_FOR).then(|| listing.clone())
    }

    fn is_empty(&self) -> bool {
        self.entries
            .lock()
            .map_or(true, |entries| entries.is_empty())
    }

    /* idle listings can be megabytes; free them */
    pub fn drop_stale(&self, now: Instant) {
        if let Ok(mut entries) = self.entries.lock() {
            entries.retain(|_, (at, _)| now.duration_since(*at) < FRESH_FOR);
        }
    }

    fn keep(&self, root: &Path, listing: Arc<Listing>, now: Instant) {
        self.drop_stale(now);

        let Ok(mut entries) = self.entries.lock() else {
            return;
        };

        if entries.len() >= MAX_FOLDERS {
            let oldest = entries
                .iter()
                .min_by_key(|(_, (at, _))| *at)
                .map(|(path, _)| path.clone());

            if let Some(oldest) = oldest {
                entries.remove(&oldest);
            }
        }

        entries.insert(root.to_path_buf(), (now, listing));
        self.filled.notify_one();
    }
}

/* no timer runs while nothing is cached */
pub async fn drop_idle_listings(app: Arc<App>, mut shutdown: watch::Receiver<bool>) {
    loop {
        if app.files.is_empty() {
            tokio::select! {
                () = app.files.filled.notified() => {}
                _ = shutdown.changed() => return,
            }
        }

        tokio::select! {
            () = tokio::time::sleep(FRESH_FOR) => app.files.drop_stale(Instant::now()),
            _ = shutdown.changed() => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use markhor_contract::folder_files::FileSource;

    use super::*;

    fn listing(file: &str) -> Arc<Listing> {
        Arc::new(Listing {
            source: FileSource::Walk,
            files: vec![file.to_owned()],
            links: Vec::new(),
            truncated: false,
        })
    }

    #[test]
    fn a_listing_is_reused_until_it_goes_stale() {
        let cache = FileCache::default();
        let start = Instant::now();
        let root = Path::new("/a");

        cache.keep(root, listing("x"), start);

        assert!(cache.fresh(root, start + FRESH_FOR / 2).is_some());
        assert!(cache.fresh(root, start + FRESH_FOR).is_none());
    }

    #[tokio::test]
    async fn a_refreshed_listing_sees_a_new_file_inside_the_fresh_window() {
        let dir = crate::files::real_tempdir::real_tempdir();
        let cache = FileCache::default();

        std::fs::write(dir.path().join("a.txt"), "a").unwrap();

        let first = cache.listing(dir.path()).await.unwrap();

        std::fs::write(dir.path().join("b.txt"), "b").unwrap();

        let cached = cache.listing(dir.path()).await.unwrap();
        let refreshed = cache.refreshed(dir.path()).await.unwrap();
        let after = cache.listing(dir.path()).await.unwrap();

        assert_eq!(first.files, ["a.txt"]);
        assert_eq!(cached.files, ["a.txt"]);
        assert_eq!(refreshed.files, ["a.txt", "b.txt"]);
        assert_eq!(after.files, ["a.txt", "b.txt"]);
    }

    #[test]
    fn an_idle_sweep_drops_stale_listings_and_keeps_fresh_ones() {
        let cache = FileCache::default();
        let start = Instant::now();

        cache.keep(Path::new("/old"), listing("x"), start);
        cache.keep(Path::new("/new"), listing("y"), start + FRESH_FOR / 2);
        cache.drop_stale(start + FRESH_FOR);

        let kept = cache
            .entries
            .lock()
            .map(|entries| entries.len())
            .unwrap_or(0);

        assert_eq!(kept, 1);
        assert!(cache.fresh(Path::new("/new"), start + FRESH_FOR).is_some());
    }

    #[test]
    fn the_cache_never_holds_more_than_its_cap() {
        let cache = FileCache::default();
        let start = Instant::now();

        for at in 0..=MAX_FOLDERS {
            let root = PathBuf::from(format!("/{at}"));

            cache.keep(
                &root,
                listing("x"),
                start + Duration::from_millis(at as u64),
            );
        }

        let kept = cache
            .entries
            .lock()
            .map(|entries| entries.len())
            .unwrap_or(0);

        assert_eq!(kept, MAX_FOLDERS);
        assert!(cache.fresh(Path::new("/0"), start).is_none());
    }
}
