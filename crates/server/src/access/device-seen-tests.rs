#![allow(clippy::unwrap_used)]

use std::os::unix::fs::PermissionsExt;

use super::*;
use crate::access::device_store::{list_devices, mint_device};

fn seen_of(dir: &Path) -> Vec<Option<u64>> {
    list_devices(dir)
        .unwrap()
        .iter()
        .map(|device| device.last_seen_unix)
        .collect()
}

#[test]
fn a_device_is_stale_when_never_seen_or_seen_a_minute_ago() {
    assert!(seen_is_stale(None, 100));
    assert!(seen_is_stale(Some(100), 160));
    assert!(!seen_is_stale(Some(100), 159));
    assert!(!seen_is_stale(Some(200), 100));
}

#[test]
fn noting_touches_memory_only_and_repeats_inside_a_minute_are_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();
    let book = SeenBook::default();

    book.note(&phone.device_id, None, 100);
    book.note(&phone.device_id, None, 130);

    assert_eq!(seen_of(dir.path()), vec![None]);
    assert_eq!(lock(&book.pending).get(&phone.device_id), Some(&100));
}

#[test]
fn flushing_writes_each_device_once_and_clears_the_queue() {
    let dir = tempfile::tempdir().unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();
    let book = SeenBook::default();

    mint_device(dir.path(), "laptop").unwrap();
    book.note(&phone.device_id, None, 42);
    book.flush(dir.path()).unwrap();

    assert_eq!(seen_of(dir.path()), vec![Some(42), None]);
    assert!(lock(&book.pending).is_empty());
}

#[test]
fn a_flush_rechecks_under_the_lock_and_a_newer_stored_time_wins_without_a_write() {
    let dir = tempfile::tempdir().unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();
    let other = SeenBook::default();
    let book = SeenBook::default();

    other.note(&phone.device_id, None, 500);
    other.flush(dir.path()).unwrap();
    book.note(&phone.device_id, None, 520);

    let meta = dir.path().join("device-meta.json");
    let stamp = std::fs::metadata(&meta).unwrap().modified().unwrap();

    std::thread::sleep(std::time::Duration::from_millis(20));
    book.flush(dir.path()).unwrap();

    assert_eq!(seen_of(dir.path()), vec![Some(500)]);
    assert_eq!(std::fs::metadata(&meta).unwrap().modified().unwrap(), stamp);
}

#[test]
fn a_failed_flush_keeps_the_times_for_the_next_one() {
    let dir = tempfile::tempdir().unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();
    let book = SeenBook::default();
    let meta = dir.path().join("device-meta.json");

    book.note(&phone.device_id, None, 77);
    std::fs::set_permissions(&meta, std::fs::Permissions::from_mode(0o644)).unwrap();

    assert!(book.flush(dir.path()).is_err());

    std::fs::set_permissions(&meta, std::fs::Permissions::from_mode(0o600)).unwrap();
    book.flush(dir.path()).unwrap();

    assert_eq!(seen_of(dir.path()), vec![Some(77)]);
}

#[test]
fn the_list_shows_a_waiting_time_over_the_stored_one() {
    let dir = tempfile::tempdir().unwrap();
    let phone = mint_device(dir.path(), "phone").unwrap();
    let book = SeenBook::default();

    book.note(&phone.device_id, None, 90);

    let mut devices = list_devices(dir.path()).unwrap();

    book.overlay(&mut devices);

    assert_eq!(devices[0].last_seen_unix, Some(90));
}
