use std::path::{Path, PathBuf};

const MARKER: &str = ".markhor-install";
const CURRENT: &str = "current";
const EMPTY_HOME: &str = "empty-folder";

/* the only folder installs write to */
pub fn agent_root(data_dir: &Path) -> PathBuf {
    data_dir.join("agents").join("antigravity")
}

pub fn current_dir(root: &Path) -> PathBuf {
    root.join(CURRENT)
}

pub fn marker_path(dir: &Path) -> PathBuf {
    dir.join(MARKER)
}

/* the agent starts here, never in a project or home folder */
pub fn empty_folder(root: &Path) -> PathBuf {
    root.join(EMPTY_HOME)
}

pub fn marker_text(version: &str, sha256: &str) -> String {
    format!("{version} {sha256}\n")
}

fn marker_version(text: &str) -> Option<&str> {
    text.split_whitespace()
        .next()
        .filter(|version| !version.is_empty())
}

/* a finished install only: the marker is written last */
pub fn installed_version(root: &Path, entry: &str) -> Option<String> {
    let dir = current_dir(root);
    let text = std::fs::read_to_string(marker_path(&dir)).ok()?;

    dir.join(entry)
        .is_file()
        .then(|| marker_version(&text).map(str::to_owned))?
}

pub fn installed_entry(root: &Path, entry: &str) -> Option<PathBuf> {
    installed_version(root, entry).map(|_| current_dir(root).join(entry))
}

#[cfg(test)]
#[path = "antigravity-layout-tests.rs"]
mod tests;
