use super::*;
use crate::cache::cache_store::CacheStore;

#[test]
fn opening_the_cache_removes_leftover_part_files_and_nothing_else() {
    let dir = tempfile::tempdir().unwrap();

    for name in [
        ".markhor-a.part",
        ".markhor-b.part",
        "outbox.json",
        "notes.part",
    ] {
        std::fs::write(dir.path().join(name), "x").unwrap();
    }

    let _store = CacheStore::new(dir.path().to_str().unwrap().into());
    let mut left: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();

    left.sort();

    assert_eq!(left, ["notes.part", "outbox.json"]);
}

#[test]
fn a_missing_folder_is_left_alone() {
    sweep("/nonexistent/markhor-cache");
}
