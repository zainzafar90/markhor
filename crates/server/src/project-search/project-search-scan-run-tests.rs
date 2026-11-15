#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::*;
use crate::project_search::index_entry::Entry;
use crate::project_search::request::SearchRequest;

#[tokio::test]
async fn a_scan_past_its_deadline_is_partial_and_finds_nothing() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "needle\n").unwrap();

    let request = SearchRequest {
        text: "needle".to_owned(),
        case_sensitive: true,
        whole_word: false,
        regex: false,
        within: None,
    };
    let entry = Entry {
        path: "a.txt".into(),
        size: 0,
        modified: None,
        text: None,
    };
    let first = Arc::new(Index::new(vec![entry], Duration::ZERO));
    let searched = scan_indexes(
        dir.path(),
        None,
        Matcher::new(&request).unwrap(),
        first,
        Index::new(Vec::new(), Duration::ZERO),
        Instant::now(),
    )
    .await
    .unwrap();

    assert!(searched.partial);
    assert!(searched.files.is_empty());
}
