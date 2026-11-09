#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::folder_files::{FileSource, FolderFiles};

use super::*;

#[test]
fn the_view_serializes_exactly_like_the_contract_shape() {
    let listing = Arc::new(Listing {
        source: FileSource::Git,
        files: vec!["a.rs".to_owned(), "src/b.rs".to_owned()],
        links: vec!["src/b.rs".to_owned()],
        truncated: true,
    });
    let env = EnvironmentId::new_v7();
    let view = FolderFilesView {
        environment_id: env,
        root: "/work".to_owned(),
        root_id: Some("ref".to_owned()),
        listing: listing.clone(),
        changed: vec!["a.rs".to_owned()],
    };
    let contract = FolderFiles {
        environment_id: env,
        root: "/work".to_owned(),
        root_id: Some("ref".to_owned()),
        source: listing.source,
        files: listing.files.clone(),
        links: listing.links.clone(),
        changed: vec!["a.rs".to_owned()],
        truncated: listing.truncated,
    };

    assert_eq!(
        serde_json::to_value(view).unwrap(),
        serde_json::to_value(contract).unwrap()
    );
}
