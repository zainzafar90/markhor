use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use crate::files::budget::{MAX_BYTES, MAX_DIRECTORIES, MAX_ENTRIES, MAX_FILES, SCAN_LIMIT};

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
pub fn walk_cancellable(root: &Path, cancelled: Arc<AtomicBool>) -> (Vec<String>, bool) {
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

        let Ok(entries) = std::fs::read_dir(root.join(&relative)) else {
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
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = relative.join(&name);

            bytes += path.as_os_str().len();

            if bytes > MAX_BYTES {
                truncated = true;
                break 'scan;
            }

            if skipped(&name) {
                continue;
            }

            let Ok(kind) = entry.file_type() else {
                truncated = true;
                continue;
            };

            if kind.is_dir() {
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
            } else if kind.is_file() || kind.is_symlink() {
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
fn walk_files(root: &Path) -> (Vec<String>, bool) {
    walk_cancellable(root, Arc::new(AtomicBool::new(false)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_and_dependency_folders_are_skipped_and_paths_are_relative() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        for path in [
            "src/main.rs",
            "README.md",
            ".git/HEAD",
            "node_modules/x/i.js",
            ".env",
        ] {
            let file = root.join(path);

            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "x").unwrap();
        }

        let (files, truncated) = walk_files(root);

        assert_eq!(files, ["README.md", "src/main.rs"]);
        assert!(!truncated);
    }

    #[test]
    fn a_symlink_is_listed_by_name_but_never_walked_into() {
        let outside = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        std::fs::write(outside.path().join("secret.txt"), "x").unwrap();
        std::fs::write(root.join("a.txt"), "x").unwrap();
        std::os::unix::fs::symlink(root.join("a.txt"), root.join("link.txt")).unwrap();
        std::os::unix::fs::symlink(outside.path(), root.join("away")).unwrap();

        let (files, _) = walk_files(root);

        assert_eq!(files, ["a.txt", "away", "link.txt"]);
    }

    #[test]
    fn empty_directories_cannot_grow_the_walk_queue_without_bound() {
        let dir = tempfile::tempdir().unwrap();

        for at in 0..=2048 {
            std::fs::create_dir(dir.path().join(format!("d{at}"))).unwrap();
        }

        let (files, truncated) = walk_files(dir.path());

        assert!(files.is_empty());
        assert!(truncated, "directory budget was never enforced");
    }

    #[test]
    fn cancelling_the_request_stops_its_background_walk() {
        let dir = tempfile::tempdir().unwrap();

        std::fs::write(dir.path().join("visible.txt"), "x").unwrap();

        let (files, truncated) = walk_cancellable(dir.path(), Arc::new(AtomicBool::new(true)));

        assert!(files.is_empty());
        assert!(truncated);
    }
}
