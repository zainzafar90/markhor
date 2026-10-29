use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use crate::files::budget::{MAX_BYTES, MAX_DIRECTORIES, MAX_ENTRIES, MAX_FILES, SCAN_LIMIT};
use crate::files::write_fd::Dir;

const MAX_DEPTH: usize = 16;

/* build and dependency folders no one opens */
const SKIPPED: &[&str] = &[
    "node_modules",
    "target",
    "dist",
    "build",
    "out",
    "vendor",
    "__pycache__",
    "venv",
];

fn skipped(name: &str) -> bool {
    name.starts_with('.') || SKIPPED.contains(&name)
}

/* breadth first; symlinks listed, never followed */
#[cfg(test)]
pub fn walk_cancellable(root: &std::path::Path, cancelled: Arc<AtomicBool>) -> (Vec<String>, bool) {
    let Ok(root) = Dir::open_root(root) else {
        return (Vec::new(), true);
    };

    walk_pinned(root, cancelled)
}

pub fn walk_pinned(root: Dir, cancelled: Arc<AtomicBool>) -> (Vec<String>, bool) {
    let mut files = Vec::new();
    let mut queue = VecDeque::from([(PathBuf::new(), 0)]);
    let mut truncated = false;
    let deadline = Instant::now() + SCAN_LIMIT;
    let mut seen = 0;
    let mut directories = 1;
    let mut bytes = 0;

    'scan: while let Some((relative, depth)) = queue.pop_front() {
        if cancelled.load(Ordering::Relaxed) || Instant::now() >= deadline {
            truncated = true;
            break;
        }

        let parts: Vec<_> = relative.iter().collect();
        let opened = crate::files::write_path::descend_all(&root, &parts, false);
        let Ok(opened) = opened else {
            truncated = true;
            continue;
        };
        let dir = opened.as_ref().unwrap_or(&root);
        let Ok(entries) = dir.entries() else {
            truncated = true;
            continue;
        };

        for entry in entries {
            if seen == MAX_ENTRIES
                || cancelled.load(Ordering::Relaxed)
                || Instant::now() >= deadline
            {
                truncated = true;
                break 'scan;
            }

            seen += 1;

            let Ok(entry) = entry else {
                truncated = true;
                continue;
            };
            let name = entry.to_string_lossy().into_owned();
            let path = relative.join(&name);

            bytes += path.as_os_str().len();

            if bytes > MAX_BYTES {
                truncated = true;
                break 'scan;
            }

            if skipped(&name) {
                continue;
            }

            let Ok(Some(facts)) = dir.facts(&entry) else {
                truncated = true;
                continue;
            };

            if facts.kind == crate::files::write_facts::Kind::Folder {
                if depth + 1 >= MAX_DEPTH {
                    truncated = true;
                    continue;
                }

                if directories == MAX_DIRECTORIES {
                    truncated = true;
                    break 'scan;
                }

                directories += 1;
                queue.push_back((path, depth + 1));
            } else if matches!(
                facts.kind,
                crate::files::write_facts::Kind::File | crate::files::write_facts::Kind::Symlink
            ) {
                if files.len() == MAX_FILES {
                    truncated = true;
                    break 'scan;
                }

                files.push(path.to_string_lossy().into_owned());
            }
        }
    }

    files.sort();

    (files, truncated)
}

#[cfg(test)]
fn walk_files(root: &std::path::Path) -> (Vec<String>, bool) {
    walk_cancellable(root, Arc::new(AtomicBool::new(false)))
}

#[cfg(test)]
#[path = "folder-files-walk-tests.rs"]
mod tests;
