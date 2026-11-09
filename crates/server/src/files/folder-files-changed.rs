use std::collections::HashSet;
use std::path::Path;

use markhor_contract::reply::ErrorCode;

use crate::files::list::Listing;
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

    only_listed(facts.files.into_iter().map(|file| file.path), listing)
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
}
