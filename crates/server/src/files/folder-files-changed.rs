use std::collections::HashSet;
use std::path::Path;

use markhor_contract::reply::ErrorCode;

use crate::files::list::Listing;
use crate::git::command::{READ_STEP, Tool, run};
use crate::git::status::read_status;

/* a failed status only drops the dots */
pub async fn reference_changed(root: &Path, listing: &Listing) -> Vec<String> {
    let facts = match read_status(root).await {
        Ok(facts) => facts,
        Err(error) if error.code() == ErrorCode::NotAGitRepo => return Vec::new(),
        Err(error) => {
            tracing::warn!(%error, "cannot read a reference folder's changes");

            return Vec::new();
        }
    };

    let prefix = match repo_prefix(root).await {
        Ok(prefix) => prefix,
        Err(error) => {
            tracing::warn!(%error, "cannot place a reference folder in its repo");

            return Vec::new();
        }
    };
    let rebased = facts
        .files
        .into_iter()
        .filter_map(|file| file.path.strip_prefix(&prefix).map(str::to_owned));

    only_listed(rebased, listing)
}

/* status paths start at the repo top, listings at the folder */
async fn repo_prefix(root: &Path) -> Result<String, crate::git::command::ToolError> {
    let shown = run(Tool::Git, root, &["rev-parse", "--show-prefix"], READ_STEP).await?;

    Ok(shown.stdout.trim_end_matches('\n').to_owned())
}

/* a parent repo reports unlisted paths */
fn only_listed(paths: impl Iterator<Item = String>, listing: &Listing) -> Vec<String> {
    let listed: HashSet<&str> = listing.files.iter().map(String::as_str).collect();
    let mut changed: Vec<String> = paths
        .filter(|path| listed.contains(path.as_str()))
        .collect();

    changed.sort();

    changed
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use markhor_contract::folder_files::FileSource;

    use super::*;

    #[test]
    fn only_paths_the_listing_holds_are_kept() {
        let listing = Listing {
            source: FileSource::Git,
            files: vec!["a.md".to_owned(), "b.md".to_owned()],
            links: Vec::new(),
            truncated: false,
        };
        let paths = ["b.md", "outside/c.md", "a.md"].map(str::to_owned);

        assert_eq!(only_listed(paths.into_iter(), &listing), ["a.md", "b.md"]);
    }

    #[tokio::test]
    async fn a_folder_inside_a_repo_gets_dots_for_its_own_changed_files() {
        let dir = tempfile::tempdir().unwrap();
        let docs = dir.path().join("docs");

        std::fs::create_dir(&docs).unwrap();
        std::fs::write(docs.join("a.md"), "one\n").unwrap();
        std::fs::write(dir.path().join("b.md"), "one\n").unwrap();

        for args in [vec!["init", "-q"], vec!["add", "."]] {
            let done = Command::new("git")
                .args(args)
                .current_dir(dir.path())
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .status()
                .unwrap();

            assert!(done.success());
        }

        let listing = Listing {
            source: FileSource::Git,
            files: vec!["a.md".to_owned(), "b.md".to_owned()],
            links: Vec::new(),
            truncated: false,
        };

        assert_eq!(reference_changed(&docs, &listing).await, ["a.md"]);
    }
}
