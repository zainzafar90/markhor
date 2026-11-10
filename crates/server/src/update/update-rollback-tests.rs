#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

use crate::store::lock::lock_data_dir;
use crate::store::open::{DATABASE_FILE, open_writer};
use crate::update::rollback_keep::{
    KEPT_BINARY, KEPT_DIR, KEPT_RECORD, Kept, promote_kept, retire_older, stage_previous,
};
use crate::update::rollback_restore::roll_back_installed;
use crate::update::rollback_space::{check_space, space_needed};
use crate::update::service::UPDATE_DIR;

const MB: u64 = 1024 * 1024;

pub(super) struct Install {
    _temp: tempfile::TempDir,
    pub(super) root: PathBuf,
    pub(super) data_dir: PathBuf,
    pub(super) update_dir: PathBuf,
    pub(super) binary: PathBuf,
}

pub(super) fn installed() -> Install {
    let temp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(temp.path()).unwrap();
    let data_dir = root.join("data");
    let update_dir = data_dir.join(UPDATE_DIR);
    let binary = root.join("bin").join(KEPT_BINARY);

    fs::create_dir_all(&update_dir).unwrap();
    fs::create_dir_all(binary.parent().unwrap()).unwrap();
    fs::write(&binary, b"old binary").unwrap();
    drop(open_writer(&data_dir.join(DATABASE_FILE)).unwrap());

    Install {
        _temp: temp,
        root,
        data_dir,
        update_dir,
        binary,
    }
}

pub(super) fn keep(install: &Install, version: &str) {
    let kept = Kept {
        version: version.to_owned(),
        binary: install.binary.clone(),
    };

    stage_previous(&install.data_dir, &install.update_dir, &kept).unwrap();
    promote_kept(&install.update_dir).unwrap();
    retire_older(&install.update_dir).unwrap();
}

pub(super) fn roll_back(install: &Install) -> Result<String, String> {
    roll_back_installed(&install.data_dir, &install.binary, None)
}

pub(super) fn mark_database(data_dir: &Path) {
    let (conn, _) = open_writer(&data_dir.join(DATABASE_FILE)).unwrap();

    conn.execute_batch("CREATE TABLE after_update (x INTEGER)")
        .unwrap();
}

pub(super) fn has_mark(data_dir: &Path) -> bool {
    let (conn, _) = open_writer(&data_dir.join(DATABASE_FILE)).unwrap();

    conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE name = 'after_update'",
        [],
        |row| row.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

#[test]
fn the_preflight_needs_room_for_the_package_and_both_copies() {
    assert_eq!(
        space_needed(40 * MB, 10 * MB),
        120 * MB + 10 * MB + 256 * MB
    );
    assert_eq!(space_needed(u64::MAX, 1), u64::MAX);
    assert!(check_space(386 * MB, space_needed(40 * MB, 10 * MB)).is_ok());

    let refusal = check_space(385 * MB, space_needed(40 * MB, 10 * MB)).unwrap_err();

    assert_eq!(
        refusal,
        "Not enough free disk to update: 385 MB free, 386 MB needed; nothing was installed"
    );
}

#[test]
fn only_one_generation_is_kept() {
    let install = installed();

    keep(&install, "v0.1.0");
    fs::write(&install.binary, b"newer binary").unwrap();
    keep(&install, "v0.2.0");

    let kept_dir = install.update_dir.join(KEPT_DIR);
    let mut names: Vec<_> = fs::read_dir(&install.update_dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();

    names.sort();
    assert_eq!(names, [KEPT_DIR]);
    assert_eq!(
        fs::read(kept_dir.join(KEPT_BINARY)).unwrap(),
        b"newer binary"
    );

    let record = fs::read_to_string(kept_dir.join(KEPT_RECORD)).unwrap();

    assert!(record.contains("v0.2.0"), "{record}");
    assert!(kept_dir.join(DATABASE_FILE).is_file());
}

#[test]
fn rollback_is_refused_while_the_server_runs() {
    let install = installed();

    keep(&install, "v0.1.0");
    fs::write(&install.binary, b"new binary").unwrap();
    mark_database(&install.data_dir);

    let _server = lock_data_dir(&install.data_dir).unwrap();
    let refusal = roll_back(&install).unwrap_err();

    assert!(refusal.contains("stop that server"), "{refusal}");
    assert_eq!(fs::read(&install.binary).unwrap(), b"new binary");
    assert!(has_mark(&install.data_dir));

    let leftovers = fs::read_dir(install.binary.parent().unwrap())
        .unwrap()
        .count();

    assert_eq!(leftovers, 1);
}

#[test]
fn rollback_puts_back_the_binary_and_the_database() {
    let install = installed();

    keep(&install, "v0.1.0");
    fs::write(&install.binary, b"new binary").unwrap();
    mark_database(&install.data_dir);

    let report = roll_back(&install).unwrap();

    assert!(report.starts_with("rolled back to v0.1.0"), "{report}");
    assert_eq!(fs::read(&install.binary).unwrap(), b"old binary");
    assert!(!has_mark(&install.data_dir));
    assert!(
        install
            .update_dir
            .join(KEPT_DIR)
            .join(KEPT_BINARY)
            .is_file()
    );
}

#[test]
fn rollback_without_a_kept_version_changes_nothing() {
    let install = installed();
    let refusal = roll_back(&install).unwrap_err();

    assert!(
        refusal.starts_with("no previous version is kept"),
        "{refusal}"
    );
    assert_eq!(fs::read(&install.binary).unwrap(), b"old binary");
}
