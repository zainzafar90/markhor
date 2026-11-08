use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::project_search::index_entry::{Budget, Entry, Index, MAX_FILE_BYTES};

/* git's own test for a binary file */
const BINARY_PROBE: usize = 8000;
const MAX_THREADS: usize = 4;

#[derive(Debug, thiserror::Error)]
pub enum LoadFailed {
    #[error("the folder is gone")]
    RootGone,
    #[error("a loading thread panicked")]
    Panicked,
    #[error("loading took too long")]
    TimedOut,
}

/* symlinked folders may not lead outside root */
pub struct Safe {
    root: PathBuf,
    seen: HashMap<String, bool>,
}

impl Safe {
    pub fn open(root: &Path) -> Result<Self, LoadFailed> {
        let root = std::fs::canonicalize(root).map_err(|_| LoadFailed::RootGone)?;

        Ok(Self {
            root,
            seen: HashMap::new(),
        })
    }

    pub fn fork(&self) -> Self {
        Self {
            root: self.root.clone(),
            seen: HashMap::new(),
        }
    }

    pub fn allows(&mut self, rel: &str) -> bool {
        let Some((parent, _)) = rel.rsplit_once('/') else {
            return true;
        };

        if let Some(known) = self.seen.get(parent) {
            return *known;
        }

        let inside = std::fs::canonicalize(self.root.join(parent))
            .is_ok_and(|real| real.starts_with(&self.root));

        self.seen.insert(parent.to_owned(), inside);

        inside
    }
}

pub fn is_binary(bytes: &[u8]) -> bool {
    bytes[..bytes.len().min(BINARY_PROBE)].contains(&0)
}

/* regular, non-symlink, text-only, under the cap */
pub fn read_text(path: &Path) -> Option<Vec<u8>> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .ok()?;
    let meta = file.metadata().ok()?;

    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return None;
    }

    let mut bytes = Vec::with_capacity(usize::try_from(meta.len()).ok()?);

    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes).ok()?;

    (bytes.len() as u64 <= MAX_FILE_BYTES && !is_binary(&bytes)).then_some(bytes)
}

/* cached entry current when size and mtime agree */
pub fn unchanged(root: &Path, entry: &Entry) -> bool {
    std::fs::symlink_metadata(root.join(&*entry.path)).is_ok_and(|meta| {
        meta.is_file() && meta.len() == entry.size && meta.modified().ok() == entry.modified
    })
}

pub fn read_rel(root: &Path, safe: &mut Safe, rel: &str) -> Option<Vec<u8>> {
    safe.allows(rel).then(|| read_text(&root.join(rel)))?
}

fn load_one(
    root: &Path,
    safe: &mut Safe,
    rel: &str,
    budget: &Budget,
    old: Option<&Entry>,
) -> Option<Entry> {
    if !safe.allows(rel) {
        return None;
    }

    let path = root.join(rel);
    let meta = std::fs::symlink_metadata(&path).ok()?;

    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return None;
    }

    let modified = meta.modified().ok();

    if let Some(old) = old.filter(|old| old.size == meta.len() && old.modified == modified) {
        let mut kept = old.clone();

        if kept
            .text
            .as_ref()
            .is_some_and(|text| !budget.take(text.len()))
        {
            kept.text = None;
        }

        return Some(kept);
    }

    if !usize::try_from(meta.len()).is_ok_and(|len| budget.has(len)) {
        return Some(Entry {
            path: rel.into(),
            size: meta.len(),
            modified,
            text: None,
        });
    }

    let bytes = read_text(&path)?;
    let size = bytes.len() as u64;
    let text = budget.take(bytes.len()).then(|| Arc::from(bytes));

    Some(Entry {
        path: rel.into(),
        size,
        modified,
        text,
    })
}

/* listing order, few threads; unreadable files drop out */
pub fn load_all(
    root: &Path,
    paths: &[String],
    old: Option<&Index>,
    budget: &Budget,
) -> Result<Vec<Entry>, LoadFailed> {
    let base = Safe::open(root)?;
    let previous: HashMap<&str, &Entry> = old
        .map(|index| index.entries.iter().map(|e| (&*e.path, e)).collect())
        .unwrap_or_default();
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let size = paths.len().div_ceil(threads.min(MAX_THREADS)).max(1);

    std::thread::scope(|scope| {
        let workers: Vec<_> = paths
            .chunks(size)
            .map(|chunk| {
                let previous = &previous;
                let mut safe = base.fork();

                scope.spawn(move || {
                    chunk
                        .iter()
                        .take_while(|_| !budget.expired())
                        .filter_map(|rel| {
                            let old = previous.get(rel.as_str()).copied();

                            load_one(root, &mut safe, rel, budget, old)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let mut entries = Vec::with_capacity(paths.len());

        for worker in workers {
            entries.extend(worker.join().map_err(|_| LoadFailed::Panicked)?);
        }

        if budget.expired() {
            return Err(LoadFailed::TimedOut);
        }

        Ok(entries)
    })
}

#[cfg(test)]
#[path = "project-search-index-load-tests.rs"]
mod tests;
