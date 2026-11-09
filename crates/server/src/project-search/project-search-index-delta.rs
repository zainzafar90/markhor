use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use crate::project_search::index_entry::{Budget, Entry, Index};
use crate::project_search::index_list::list_paths;
use crate::project_search::index_load::load_all;

/* slower listings keep the old index */
pub const LIST_WAIT: Duration = Duration::from_millis(300);
const MAX_NEW: usize = 5_000;
const NEW_BYTES: usize = 8 * 1024 * 1024;
const LOAD_WAIT: Duration = Duration::from_secs(2);

/* file clocks are coarser than ours */
const CLOCK_SLACK: Duration = Duration::from_secs(2);

/* listed files missing from the index */
pub async fn added(root: &Path, index: &Index, list_wait: Duration) -> Vec<Entry> {
    let Ok(Ok(listed)) = tokio::time::timeout(list_wait, list_paths(root)).await else {
        return Vec::new();
    };
    let since = index.listed_at.checked_sub(CLOCK_SLACK);
    let fresh: Vec<String> = listed
        .into_iter()
        .filter(|path| is_new(index, root, path, since))
        .take(MAX_NEW)
        .collect();

    if fresh.is_empty() {
        return Vec::new();
    }

    let root = root.to_path_buf();
    let loaded = tokio::task::spawn_blocking(move || {
        let budget = Budget::with_deadline(NEW_BYTES, Instant::now() + LOAD_WAIT);

        load_all(&root, &fresh, None, &budget)
    })
    .await;

    match loaded {
        Ok(Ok(entries)) => entries,
        Ok(Err(error)) => {
            tracing::warn!(%error, "project search new files not loaded");

            Vec::new()
        }
        Err(error) => {
            tracing::warn!(%error, "project search new files task failed");

            Vec::new()
        }
    }
}

/* listed paths unknown to the index; skipped ones need a newer mtime */
fn is_new(index: &Index, root: &Path, path: &str, since: Option<SystemTime>) -> bool {
    let known = |entries: &[Entry]| {
        entries
            .binary_search_by(|entry| (*entry.path).cmp(path))
            .is_ok()
    };

    if known(&index.entries) {
        return false;
    }

    index
        .skipped
        .binary_search_by(|kept| (**kept).cmp(path))
        .is_err()
        || made_since(root, path, since)
}

fn made_since(root: &Path, path: &str, since: Option<SystemTime>) -> bool {
    let Some(since) = since else {
        return true;
    };

    std::fs::symlink_metadata(root.join(path))
        .and_then(|meta| meta.modified())
        .is_ok_and(|modified| modified >= since)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_files_new_since_the_index_are_returned() {
        let dir = tempfile::tempdir().unwrap();

        std::fs::write(dir.path().join("old.txt"), "a\n").unwrap();

        let index = crate::project_search::index_build::build(dir.path(), None)
            .await
            .unwrap();

        assert!(added(dir.path(), &index, LIST_WAIT).await.is_empty());

        std::fs::write(dir.path().join("new.txt"), "b\n").unwrap();

        let found = added(dir.path(), &index, LIST_WAIT).await;

        assert_eq!(found.len(), 1);
        assert_eq!(&*found[0].path, "new.txt");
    }
}
