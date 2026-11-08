use std::ffi::OsStr;

use crate::files::list::Listing;
use crate::files::write_facts::Kind;
use crate::files::write_fd::Dir;
use crate::files::write_path::duplicate;
use crate::op_error::OpError;

/* lstat only: a link is marked, never followed */
pub fn links_among(dir: &Dir, files: &[String]) -> Vec<String> {
    let mut links = Vec::new();
    let mut unreadable = 0_usize;

    for path in files {
        match dir.facts(OsStr::new(path)) {
            Ok(Some(facts)) if facts.kind == Kind::Symlink => links.push(path.clone()),
            Ok(_) => {}
            Err(_) => unreadable += 1,
        }
    }

    if unreadable > 0 {
        tracing::warn!(
            unreadable,
            "some listed files could not be checked for links"
        );
    }

    links
}

pub async fn with_links(dir: &Dir, mut listing: Listing) -> Result<Listing, OpError> {
    let pinned = duplicate(dir)
        .map_err(|error| OpError::Persistence(format!("cannot keep the folder open: {error}")))?;
    let files = std::mem::take(&mut listing.files);
    let (files, links) = tokio::task::spawn_blocking(move || {
        let links = links_among(&pinned, &files);

        (files, links)
    })
    .await
    .map_err(|join| OpError::Persistence(format!("link check failed: {join}")))?;

    Ok(Listing {
        files,
        links,
        ..listing
    })
}

#[cfg(test)]
#[path = "folder-files-links-tests.rs"]
mod tests;
