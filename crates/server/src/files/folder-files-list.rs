use std::path::Path;

use zenro_contract::folder_files::FileSource;

use crate::files::walk::{MAX_FILES, walk_files};
use crate::git::command::{READ_STEP, Tool, run};
use crate::op_error::OpError;
use crate::project::paths::{WORKTREES_DIR, path_not_found};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
    pub source: FileSource,
    pub files: Vec<String>,
    pub truncated: bool,
}

/* tracked plus untracked, .gitignore respected */
const LS_FILES: &[&str] = &[
    "ls-files",
    "-z",
    "--cached",
    "--others",
    "--exclude-standard",
];

pub fn git_listing(stdout: &str) -> Listing {
    let mut files: Vec<String> = stdout
        .split('\0')
        .filter(|path| !path.is_empty() && !path.starts_with(WORKTREES_DIR))
        .map(str::to_owned)
        .collect();

    files.sort();
    files.dedup();

    let truncated = files.len() > MAX_FILES;

    files.truncate(MAX_FILES);

    Listing {
        source: FileSource::Git,
        files,
        truncated,
    }
}

/* git when it is a repo, else a bounded walk */
pub async fn list_folder(root: &Path) -> Result<Listing, OpError> {
    if !root.is_dir() {
        return Err(path_not_found());
    }

    match run(Tool::Git, root, LS_FILES, READ_STEP).await {
        Ok(output) if output.success => return Ok(git_listing(&output.stdout)),
        Ok(_) => {}
        Err(error) => tracing::info!(%error, "git ls-files unavailable; walking"),
    }

    let root = root.to_path_buf();
    let (files, truncated) = tokio::task::spawn_blocking(move || walk_files(&root))
        .await
        .map_err(|join| OpError::Persistence(format!("file walk failed: {join}")))?;

    Ok(Listing {
        source: FileSource::Walk,
        files,
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_output_is_sorted_deduped_and_hides_zenro_worktrees() {
        let listing = git_listing("src/b.rs\0README.md\0src/b.rs\0.zenro-worktrees/x/a\0");

        assert_eq!(listing.files, ["README.md", "src/b.rs"]);
        assert!(!listing.truncated);
    }

    #[test]
    fn more_than_the_cap_is_cut_and_says_so() {
        let many: String = (0..=MAX_FILES).map(|at| format!("f{at:06}\0")).collect();
        let listing = git_listing(&many);

        assert_eq!(listing.files.len(), MAX_FILES);
        assert!(listing.truncated);
    }
}
