use std::time::Duration;

use super::*;
use crate::cache::cache_outbox::StoredFile;

fn on_disk() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap().to_owned();

    (dir, path)
}

#[test]
fn a_draft_reaches_disk_by_flush_and_survives_a_new_store() {
    let (_guard, path) = on_disk();
    let store = DraftStore::new(path.clone());

    store.set("c1", "half a thought", 0).unwrap();
    store.flush().unwrap();

    assert_eq!(DraftStore::new(path).get("c1"), "half a thought");
}

#[test]
fn writes_coalesce_on_a_background_thread() {
    let (guard, path) = on_disk();
    let store = DraftStore::new(path);

    for n in 0..50 {
        store.set("c1", &format!("draft {n}"), 0).unwrap();
    }

    assert!(
        !guard.path().join(FILE).exists()
            || std::fs::read_to_string(guard.path().join(FILE)).is_ok()
    );
    std::thread::sleep(Duration::from_millis(700));
    assert!(
        std::fs::read_to_string(guard.path().join(FILE))
            .unwrap()
            .contains("draft 49")
    );
}

#[test]
fn clearing_removes_and_memory_only_stores_work() {
    let store = DraftStore::new(String::new());

    store.set("c1", "x", 0).unwrap();
    assert_eq!(store.get("c1"), "x");
    store.set("c1", "", 0).unwrap();
    assert_eq!(store.get("c1"), "");
    assert!(
        store
            .set("c1", &"y".repeat(MAX_DRAFT_BYTES + 1), 0)
            .is_err()
    );
}

#[test]
fn a_wipe_clears_the_file_and_fences_old_handles() {
    let (guard, path) = on_disk();
    let store = DraftStore::new(path);

    store.set("c1", "secret", 0).unwrap();
    store.flush().unwrap();
    store.wipe().unwrap();

    assert!(!guard.path().join(FILE).exists());
    assert_eq!(store.get("c1"), "");
    assert!(matches!(
        store.set("c1", "late", 0),
        Err(CoreError::Unpaired)
    ));
    store.set("c1", "new", store.generation()).unwrap();
}

#[test]
fn an_unreadable_file_is_kept_surfaced_and_never_overwritten() {
    let (guard, path) = on_disk();

    std::fs::write(guard.path().join(FILE), "{broken").unwrap();

    let store = DraftStore::new(path);

    assert_eq!(store.get("c1"), "");
    assert!(store.problem().is_some());
    assert!(store.set("c1", "x", 0).is_err());
    assert_eq!(
        std::fs::read_to_string(guard.path().join(FILE)).unwrap(),
        "{broken"
    );
}

#[test]
fn a_missing_file_is_just_empty() {
    let (_guard, path) = on_disk();
    let store = DraftStore::new(path);

    assert_eq!(store.get("c1"), "");
    assert!(store.problem().is_none());
}

#[test]
fn a_failed_write_stays_dirty_is_reported_and_flush_retries() {
    let (guard, path) = on_disk();
    let store = DraftStore::new(path);

    std::fs::create_dir(guard.path().join(format!("{FILE}.tmp"))).unwrap();
    store.set("c1", "keep me", 0).unwrap();

    assert!(store.flush().is_err());
    assert!(store.problem().is_some());
    assert!(store.flush().is_err());

    std::fs::remove_dir(guard.path().join(format!("{FILE}.tmp"))).unwrap();
    store.flush().unwrap();

    assert!(store.problem().is_none());
    assert_eq!(
        DraftStore::new(guard.path().to_str().unwrap().to_owned()).get("c1"),
        "keep me"
    );
}

#[test]
fn the_background_writer_keeps_retrying_after_a_failure() {
    let (guard, path) = on_disk();
    let store = DraftStore::new(path);
    let blocker = guard.path().join(format!("{FILE}.tmp"));

    std::fs::create_dir(&blocker).unwrap();
    store.set("c1", "later", 0).unwrap();
    std::thread::sleep(Duration::from_millis(700));
    std::fs::remove_dir(&blocker).unwrap();
    std::thread::sleep(Duration::from_millis(2_700));

    assert!(
        std::fs::read_to_string(guard.path().join(FILE))
            .unwrap()
            .contains("later")
    );
}

#[test]
fn a_save_failure_and_its_recovery_are_announced_once_each() {
    let (guard, path) = on_disk();
    let store = DraftStore::new(path);
    let told = Arc::new(std::sync::atomic::AtomicU32::new(0));
    let count = told.clone();

    store.on_problem_change(Arc::new(move || {
        count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }));
    store.set("c1", "kept", 0).unwrap();
    std::fs::create_dir(guard.path().join("drafts.json.tmp")).unwrap();
    assert!(store.flush().is_err());
    assert!(store.flush().is_err());
    assert_eq!(told.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert!(store.problem().is_some());

    std::fs::remove_dir(guard.path().join("drafts.json.tmp")).unwrap();
    store.set("c1", "kept again", 0).unwrap();
    store.flush().unwrap();

    assert_eq!(told.load(std::sync::atomic::Ordering::SeqCst), 2);
    assert!(store.problem().is_none());
}

#[test]
fn files_ride_with_the_text_in_one_write() {
    let (_guard, path) = on_disk();
    let store = DraftStore::new(path.clone());
    let file = StoredFile::unnamed("a1".to_owned());

    store
        .set_with_files("c1", "edit me", std::slice::from_ref(&file), 0)
        .unwrap();
    store.flush().unwrap();

    let again = DraftStore::new(path);

    assert_eq!(again.get("c1"), "edit me");
    assert_eq!(again.files("c1"), vec![file]);
    again.clear_files("c1", 0).unwrap();
    assert!(again.files("c1").is_empty());
}
