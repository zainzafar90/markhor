#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::maintenance::listen::write_listen;
use crate::maintenance::status::read_status;
use crate::maintenance::status_text::{format_bytes, status_text};
use crate::store::lock::lock_data_dir;
use crate::store::open::{DATABASE_FILE, open_writer};

#[test]
fn an_empty_folder_is_not_running_and_reports_nothing_else() {
    let dir = tempfile::tempdir().unwrap();
    let report = read_status(dir.path()).unwrap();

    assert!(!report.running);
    assert_eq!(report.schema_version, None);
    assert_eq!(report.store_bytes, None);
    assert_eq!(report.chats, None);
    assert!(status_text(&report).starts_with("markhor is not running"));
}

#[test]
fn a_stopped_store_still_reports_what_the_disk_holds() {
    let dir = tempfile::tempdir().unwrap();
    let _ = open_writer(&dir.path().join(DATABASE_FILE)).unwrap();
    let report = read_status(dir.path()).unwrap();

    assert!(!report.running);
    assert_eq!(report.chats, Some(0));
    assert_eq!(report.active_runs, Some(0));
    assert!(report.store_bytes.unwrap() > 0);
    assert!(report.schema_version.unwrap() > 0);
    assert_eq!(report.listening, None, "a stale address is not trusted");
}

#[test]
fn a_held_folder_lock_reads_as_running_with_its_address() {
    let dir = tempfile::tempdir().unwrap();
    let _lock = lock_data_dir(dir.path()).unwrap();

    write_listen(dir.path(), "127.0.0.1:7420".parse().unwrap()).unwrap();

    let report = read_status(dir.path()).unwrap();

    assert!(report.running);
    assert_eq!(report.listening.as_deref(), Some("127.0.0.1:7420"));
    assert!(status_text(&report).contains("127.0.0.1:7420"));
}

#[test]
fn an_offline_job_holding_the_lock_is_not_a_running_server() {
    let dir = tempfile::tempdir().unwrap();

    write_listen(dir.path(), "127.0.0.1:7420".parse().unwrap()).unwrap();

    let _lock = lock_data_dir(dir.path()).unwrap();
    let report = read_status(dir.path()).unwrap();

    assert!(!report.running);
    assert_eq!(report.listening, None);
}

#[test]
fn status_writes_nothing_into_the_folder() {
    let dir = tempfile::tempdir().unwrap();

    read_status(dir.path()).unwrap();

    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn bytes_read_in_plain_units() {
    assert_eq!(format_bytes(512), "512 B");
    assert_eq!(format_bytes(1536), "1.5 KiB");
    assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MiB");
}
