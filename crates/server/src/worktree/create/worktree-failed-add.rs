use std::path::Path;

use crate::git::repo::git;
use crate::op_error::OpError;

/* failed hook leaves worktree and branch */
pub async fn discard_failed_add(
    project: &Path,
    branch: &str,
    folder_name: &str,
) -> Result<bool, OpError> {
    let listing = git(project, &["worktree", "list", "--porcelain"]).await?;

    let Some(folder) = our_folder(&listing, branch, folder_name) else {
        return Ok(false);
    };

    git(project, &["worktree", "remove", "--force", folder]).await?;
    git(project, &["branch", "-D", branch]).await?;

    Ok(true)
}

/* never remove another chat's worktree */
fn our_folder<'a>(listing: &'a str, branch: &str, folder_name: &str) -> Option<&'a str> {
    let wanted = format!("branch refs/heads/{branch}");
    let suffix = format!("/{folder_name}");

    listing
        .split("\n\n")
        .filter(|entry| entry.lines().any(|line| line == wanted))
        .find_map(|entry| {
            entry
                .lines()
                .find_map(|line| line.strip_prefix("worktree "))
        })
        .filter(|folder| folder.ends_with(&suffix))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTING: &str = "worktree /p\nHEAD a\nbranch refs/heads/main\n\nworktree /p/w\nHEAD b\nbranch refs/heads/fix/x\n";

    #[test]
    fn the_folder_is_the_entry_that_holds_the_branch_under_our_name() {
        assert_eq!(our_folder(LISTING, "fix/x", "w"), Some("/p/w"));
        assert_eq!(our_folder(LISTING, "fix/y", "w"), None);
    }

    #[test]
    fn a_worktree_with_another_name_is_left_alone() {
        assert_eq!(our_folder(LISTING, "fix/x", "other"), None);
    }
}
