use std::path::{Path, PathBuf};
use std::time::Instant;

/* links are never followed; false: the deadline stopped the walk early */
pub fn walk(
    root: &Path,
    deadline: Instant,
    skip_dir: impl Fn(&str) -> bool,
    mut visit: impl FnMut(&std::fs::Metadata),
) -> bool {
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];

    while let Some(dir) = pending.pop() {
        if Instant::now() >= deadline {
            return false;
        }

        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };

            visit(&meta);

            let name = entry.file_name();

            if meta.is_dir() && !skip_dir(&name.to_string_lossy()) {
                pending.push(path);
            }
        }
    }

    true
}
