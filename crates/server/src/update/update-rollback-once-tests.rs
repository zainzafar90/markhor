#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;

use crate::update::rollback_tests::{has_mark, installed, keep, mark_database, roll_back};

#[test]
fn a_second_rollback_is_refused_and_keeps_newer_work() {
    let install = installed();

    keep(&install, "v0.1.0");
    fs::write(&install.binary, b"new binary").unwrap();
    roll_back(&install).unwrap();

    mark_database(&install.data_dir);

    let refusal = roll_back(&install).unwrap_err();

    assert!(
        refusal.contains("already rolled back to v0.1.0"),
        "{refusal}"
    );
    assert!(has_mark(&install.data_dir));
    assert_eq!(fs::read(&install.binary).unwrap(), b"old binary");
}

#[test]
fn the_next_update_keeps_a_fresh_copy_that_can_roll_back() {
    let install = installed();

    keep(&install, "v0.1.0");
    fs::write(&install.binary, b"new binary").unwrap();
    roll_back(&install).unwrap();
    /* the kept-aside name has one-second resolution */
    std::thread::sleep(std::time::Duration::from_millis(1100));

    keep(&install, "v0.1.0");
    fs::write(&install.binary, b"second new binary").unwrap();
    mark_database(&install.data_dir);

    roll_back(&install).unwrap();

    assert!(!has_mark(&install.data_dir));
    assert_eq!(fs::read(&install.binary).unwrap(), b"old binary");
}
