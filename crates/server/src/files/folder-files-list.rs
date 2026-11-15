use std::path::Path;

use markhor_contract::folder_files::FileSource;

use crate::files::budget::{MAX_BYTES, MAX_ENTRIES, MAX_FILES, SCAN_LIMIT, WalkCancellation};
use crate::files::git::git_files_at;
use crate::files::links::with_links;
use crate::files::walk::walk_pinned;
use crate::files::write_fd::Dir;
use crate::files::write_path::duplicate;
use crate::files::write_remove::is_scratch_path;
use crate::git::command::{Tool, ToolError};
use crate::op_error::OpError;
use crate::project::paths::{WORKTREES_DIR, path_not_found};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
    pub source: FileSource,
    pub files: Vec<String>,
    /* the files that are symlinks */
    pub links: Vec<String>,
    pub truncated: bool,
}

pub fn git_listing(stdout: &str) -> Listing {
    let mut files = Vec::new();
    let mut bytes = 0;
    let mut truncated = false;

    for (at, path) in stdout.split_terminator('\0').enumerate() {
        bytes += path.len() + 1;

        if at == MAX_ENTRIES || bytes > MAX_BYTES || files.len() == MAX_FILES {
            truncated = true;
            break;
        }

        if !path.is_empty() && !path.starts_with(WORKTREES_DIR) && !is_scratch_path(path) {
            files.push(path.to_owned());
        }
    }

    files.sort();
    files.dedup();

    Listing {
        source: FileSource::Git,
        files,
        links: Vec::new(),
        truncated,
    }
}

pub async fn list_folder(root: &Path) -> Result<Listing, OpError> {
    if !root.is_dir() {
        return Err(path_not_found());
    }

    let dir = Dir::open_pinned(root).map_err(|error| match error.kind() {
        std::io::ErrorKind::InvalidInput => OpError::rejected(
            markhor_contract::reply::ErrorCode::PathOutsideHome,
            format!("the chat folder moved behind a link: {error}"),
        ),
        _ => OpError::Persistence(format!("cannot open the folder: {error}")),
    })?;

    list_at(dir).await
}

pub async fn list_reference(root: &Path) -> Result<Listing, OpError> {
    let dir = Dir::open_pinned(root).map_err(|error| {
        OpError::rejected(
            markhor_contract::reply::ErrorCode::PathOutsideHome,
            format!("cannot pin the reference folder: {error}"),
        )
    })?;

    list_at(dir).await
}

async fn list_at(dir: Dir) -> Result<Listing, OpError> {
    let listing = match git_files_at(&dir).await {
        Ok(Some(listing)) => listing,
        Ok(None) | Err(ToolError::Missing(Tool::Git)) => walk_listing(&dir).await?,
        Err(error) => return Err(error.into()),
    };

    with_links(&dir, listing).await
}

async fn walk_listing(dir: &Dir) -> Result<Listing, OpError> {
    let walked = duplicate(dir)
        .map_err(|error| OpError::Persistence(format!("cannot keep the folder open: {error}")))?;
    let cancellation = WalkCancellation::default();
    let cancelled = cancellation.0.clone();
    let walking = tokio::task::spawn_blocking(move || walk_pinned(walked, cancelled));
    let (files, truncated) = tokio::time::timeout(SCAN_LIMIT, walking)
        .await
        .map_err(|_| OpError::Persistence("file walk timed out".to_owned()))?
        .map_err(|join| OpError::Persistence(format!("file walk failed: {join}")))?;

    Ok(Listing {
        source: FileSource::Walk,
        files,
        links: Vec::new(),
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::real_tempdir::real_tempdir;

    #[tokio::test]
    async fn a_chat_folder_swapped_for_a_link_is_refused_not_listed() {
        let holder = real_tempdir();
        let outside = real_tempdir();
        let chat = holder.path().join("chat");

        std::fs::write(outside.path().join("secret.txt"), "x").unwrap();
        std::os::unix::fs::symlink(outside.path(), &chat).unwrap();

        assert_eq!(
            list_folder(&chat).await.unwrap_err().code(),
            markhor_contract::reply::ErrorCode::PathOutsideHome
        );
    }

    #[test]
    fn git_output_is_sorted_deduped_and_hides_markhor_worktrees() {
        let listing = git_listing("src/b.rs\0README.md\0src/b.rs\0.markhor-worktrees/x/a\0");

        assert_eq!(listing.files, ["README.md", "src/b.rs"]);
        assert!(!listing.truncated);
    }

    #[test]
    fn a_half_finished_write_never_reaches_the_tree() {
        let listing = git_listing("src/a.rs\0src/.markhor-save-01920000\0.markhor-restore-x\0");

        assert_eq!(listing.files, ["src/a.rs"]);
    }

    #[test]
    fn more_than_the_cap_is_cut_and_says_so() {
        let many: String = (0..=MAX_FILES).map(|at| format!("f{at:06}\0")).collect();
        let listing = git_listing(&many);

        assert_eq!(listing.files.len(), MAX_FILES);
        assert!(listing.truncated);
    }

    #[test]
    fn path_bytes_are_capped_before_allocating_the_entire_git_listing() {
        let listing = git_listing(&format!("{}\0last\0", "x".repeat(4 * 1024 * 1024 + 1)));

        assert!(listing.truncated);
        assert!(listing.files.iter().map(String::len).sum::<usize>() <= 4 * 1024 * 1024);
    }

    #[test]
    fn duplicate_entries_cannot_make_git_enumeration_unbounded() {
        let listing = git_listing(&"same\0".repeat(100_001));

        assert!(listing.truncated);
    }
}
