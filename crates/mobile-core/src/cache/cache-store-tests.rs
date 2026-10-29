use std::collections::HashMap;

use super::*;

fn snapshot(title: &str) -> Snapshot {
    Snapshot {
        origin: "https://a.test".into(),
        chats: Vec::new(),
        projects: HashMap::from([("p".into(), title.into())]),
    }
}

fn store() -> (tempfile::TempDir, CacheStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = CacheStore::new(dir.path().to_str().unwrap().into());

    (dir, store)
}

fn name_on_disk(store: &CacheStore) -> Option<String> {
    let found = store.load("https://a.test").unwrap()?;

    found.projects.get("p").cloned()
}

#[test]
fn a_write_after_a_clear_is_dropped() {
    let (_guard, store) = store();

    store.begin(1);
    assert!(store.save(1, 1, &snapshot("one")).unwrap());
    store.clear(2).unwrap();

    assert!(!store.save(1, 2, &snapshot("late")).unwrap());
    assert_eq!(name_on_disk(&store), None);
}

#[test]
fn a_write_for_the_old_pairing_is_dropped_after_a_re_pair() {
    let (_guard, store) = store();

    store.begin(1);
    store.clear(2).unwrap();

    assert!(!store.save(1, 5, &snapshot("old server")).unwrap());
    assert!(store.save(2, 1, &snapshot("new server")).unwrap());
    assert_eq!(name_on_disk(&store).as_deref(), Some("new server"));
}

#[test]
fn an_older_snapshot_never_replaces_a_newer_one() {
    let (_guard, store) = store();

    store.begin(1);
    assert!(store.save(1, 7, &snapshot("newer")).unwrap());

    assert!(!store.save(1, 6, &snapshot("older")).unwrap());
    assert!(!store.save(1, 7, &snapshot("same")).unwrap());
    assert_eq!(name_on_disk(&store).as_deref(), Some("newer"));
}

#[test]
fn concurrent_writers_leave_a_whole_file_and_no_temp_files() {
    let (guard, store) = store();
    let store = std::sync::Arc::new(store);

    store.begin(1);

    let writers: Vec<_> = (1..=8u64)
        .map(|revision| {
            let store = store.clone();

            std::thread::spawn(move || {
                let _ = store.save(1, revision, &snapshot(&format!("r{revision}")));
            })
        })
        .collect();

    for writer in writers {
        writer.join().unwrap();
    }

    let leftovers = std::fs::read_dir(guard.path())
        .unwrap()
        .filter(|entry| {
            entry
                .as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp")
        })
        .count();

    assert_eq!(leftovers, 0);
    assert!(name_on_disk(&store).is_some());
}

#[test]
fn an_unconfigured_store_does_nothing() {
    let store = CacheStore::new(String::new());

    assert!(!store.save(0, 1, &snapshot("x")).unwrap());
    assert!(store.load("https://a.test").unwrap().is_none());
    store.clear(1).unwrap();
}
