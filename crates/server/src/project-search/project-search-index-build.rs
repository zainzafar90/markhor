use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::project_search::index_entry::{Budget, Entry, INDEX_BYTES, Index, metadata_bytes};
use crate::project_search::index_list::{ListFailed, list_paths};
use crate::project_search::index_load::{LoadFailed, load_all};

#[derive(Debug, thiserror::Error)]
pub enum BuildFailed {
    #[error("cannot list the folder: {0}")]
    List(#[from] ListFailed),
    #[error("cannot read the files: {0}")]
    Load(#[from] LoadFailed),
    #[error("the loading task did not finish: {0}")]
    Task(#[from] tokio::task::JoinError),
}

const LOAD_LIMIT: Duration = Duration::from_secs(30);

/* fresh listing; unchanged files keep cached text */
pub async fn build(root: &Path, old: Option<Arc<Index>>) -> Result<Index, BuildFailed> {
    let started = Instant::now();
    let paths = list_paths(root).await?;
    let root = root.to_path_buf();
    let (entries, skipped) = tokio::task::spawn_blocking(move || {
        let meta: usize = paths.iter().map(|path| metadata_bytes(path)).sum();
        let cap = INDEX_BYTES.saturating_sub(meta);
        let budget = Budget::with_deadline(cap, Instant::now() + LOAD_LIMIT);

        let entries = load_all(&root, &paths, old.as_deref(), &budget)?;
        let skipped = unloaded(&paths, &entries);

        Ok::<_, LoadFailed>((entries, skipped))
    })
    .await??;
    let mut index = Index::new(entries, started.elapsed());

    index.skipped = skipped;

    Ok(index)
}

/* entries are a subsequence of the listing */
fn unloaded(paths: &[String], entries: &[Entry]) -> Vec<Box<str>> {
    let mut kept = entries.iter().map(|entry| &*entry.path).peekable();

    paths
        .iter()
        .filter(|path| kept.next_if_eq(&path.as_str()).is_none())
        .map(|path| path.as_str().into())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_plain_folder_builds_an_index_of_its_text_files() {
        let dir = crate::files::real_tempdir::real_tempdir();

        std::fs::write(dir.path().join("a.txt"), "one\n").unwrap();
        std::fs::write(dir.path().join("b.bin"), b"a\0").unwrap();
        std::fs::write(dir.path().join("big.txt"), vec![b'x'; 4 * 1024 * 1024 + 1]).unwrap();

        let index = build(dir.path(), None).await.unwrap();

        assert_eq!(index.entries.len(), 1);
        assert_eq!(&*index.entries[0].path, "a.txt");
        assert_eq!(index.uncached, 0);
        assert_eq!(&*index.skipped[0], "big.txt");
    }

    #[tokio::test]
    async fn a_rebuild_reuses_the_text_of_files_that_did_not_change() {
        let dir = crate::files::real_tempdir::real_tempdir();

        std::fs::write(dir.path().join("a.txt"), "one\n").unwrap();

        let first = Arc::new(build(dir.path(), None).await.unwrap());

        std::fs::write(dir.path().join("new.txt"), "two\n").unwrap();

        let next = build(dir.path(), Some(first.clone())).await.unwrap();

        assert_eq!(next.entries.len(), 2);
        assert!(Arc::ptr_eq(
            next.entries[0].text.as_ref().unwrap(),
            first.entries[0].text.as_ref().unwrap()
        ));
    }
}
