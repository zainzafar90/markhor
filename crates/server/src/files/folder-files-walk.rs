use std::collections::VecDeque;
use std::path::{Path, PathBuf};

pub const MAX_FILES: usize = 25_000;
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
pub fn walk_files(root: &Path) -> (Vec<String>, bool) {
    let mut files = Vec::new();
    let mut queue = VecDeque::from([(PathBuf::new(), 0)]);
    let mut truncated = false;

    while let Some((relative, depth)) = queue.pop_front() {
        let Ok(entries) = std::fs::read_dir(root.join(&relative)) else {
            continue;
        };
        let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();

        entries.sort_by_key(|entry| entry.file_name());

        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Ok(kind) = entry.file_type() else {
                continue;
            };

            if skipped(&name) {
                continue;
            }

            let path = relative.join(&name);

            if kind.is_dir() && depth + 1 < MAX_DEPTH {
                queue.push_back((path, depth + 1));
            } else if kind.is_file() || kind.is_symlink() {
                if files.len() == MAX_FILES {
                    truncated = true;
                    break;
                }

                files.push(path.to_string_lossy().into_owned());
            }
        }

        if truncated {
            break;
        }
    }

    files.sort();

    (files, truncated)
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
}
