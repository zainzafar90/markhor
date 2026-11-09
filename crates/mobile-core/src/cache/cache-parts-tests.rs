use super::*;
use crate::cache::cache_store::CacheStore;

fn age(path: &std::path::Path) {
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 3600);

    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(old)
        .unwrap();
}

#[test]
fn a_part_a_live_download_is_still_writing_survives_the_sweep() {
    let dir = tempfile::tempdir().unwrap();
    let live = dir.path().join(".markhor-live.part");

    std::fs::write(&live, "x").unwrap();

    let _store = CacheStore::new(dir.path().to_str().unwrap().into());

    assert!(live.exists());
}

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
        age(&dir.path().join(name));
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
