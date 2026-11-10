#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use rusqlite::config::DbConfig;

use crate::access::private_file::write_private_json;
use crate::store::open::{DATABASE_FILE, open_writer, read_only_flags};
use crate::update::rollback_keep::{
    KEPT_BINARY, KEPT_DIR, KEPT_RECORD, Kept, RETIRED_DIR, STAGING_DIR, discard_staged,
    stage_previous,
};
use crate::update::rollback_tests::{has_mark, installed, keep, mark_database, roll_back};

fn staging_path(binary: &Path) -> PathBuf {
    binary.with_file_name(format!(".{KEPT_BINARY}.rollback-{}", std::process::id()))
}

fn kept_record(update_dir: &Path) -> String {
    fs::read_to_string(update_dir.join(KEPT_DIR).join(KEPT_RECORD)).unwrap()
}

#[test]
fn a_planted_staging_link_is_not_written_through() {
    let install = installed();
    let victim = install.root.join("victim");

    keep(&install, "v0.1.0");
    fs::write(&install.binary, b"new binary").unwrap();
    fs::write(&victim, b"victim").unwrap();
    std::os::unix::fs::symlink(&victim, staging_path(&install.binary)).unwrap();

    roll_back(&install).unwrap();

    assert_eq!(fs::read(&victim).unwrap(), b"victim");
    assert_eq!(fs::read(&install.binary).unwrap(), b"old binary");
    assert!(!staging_path(&install.binary).exists());
}

#[test]
fn a_tampered_record_path_is_refused() {
    let install = installed();
    let elsewhere = install.root.join("elsewhere").join(KEPT_BINARY);

    keep(&install, "v0.1.0");
    fs::create_dir_all(elsewhere.parent().unwrap()).unwrap();
    fs::write(&elsewhere, b"other tool").unwrap();
    fs::write(&install.binary, b"new binary").unwrap();
    mark_database(&install.data_dir);

    let tampered = Kept {
        version: "v0.1.0".to_owned(),
        binary: elsewhere.clone(),
    };

    write_private_json(
        &install.update_dir.join(KEPT_DIR).join(KEPT_RECORD),
        &tampered,
    )
    .unwrap();

    let refusal = roll_back(&install).unwrap_err();

    assert!(refusal.contains("not the installed"), "{refusal}");
    assert_eq!(fs::read(&elsewhere).unwrap(), b"other tool");
    assert_eq!(fs::read(&install.binary).unwrap(), b"new binary");
    assert!(has_mark(&install.data_dir));
}

#[test]
fn a_refused_update_keeps_the_saved_generation() {
    let install = installed();
    let newer = Kept {
        version: "v0.2.0".to_owned(),
        binary: install.binary.clone(),
    };

    keep(&install, "v0.1.0");
    fs::write(&install.binary, b"new binary").unwrap();
    stage_previous(&install.data_dir, &install.update_dir, &newer).unwrap();
    discard_staged(&install.update_dir).unwrap();

    assert!(kept_record(&install.update_dir).contains("v0.1.0"));
    assert!(!install.update_dir.join(STAGING_DIR).exists());
    assert_eq!(
        fs::read(install.update_dir.join(KEPT_DIR).join(KEPT_BINARY)).unwrap(),
        b"old binary"
    );
}

#[test]
fn an_interrupted_rotation_is_recovered_by_rollback() {
    let install = installed();
    let update_dir = &install.update_dir;

    keep(&install, "v0.1.0");
    fs::write(&install.binary, b"new binary").unwrap();
    mark_database(&install.data_dir);
    fs::rename(update_dir.join(KEPT_DIR), update_dir.join(RETIRED_DIR)).unwrap();
    fs::create_dir(update_dir.join(STAGING_DIR)).unwrap();

    let report = roll_back(&install).unwrap();

    assert!(report.starts_with("rolled back to v0.1.0"), "{report}");
    assert_eq!(fs::read(&install.binary).unwrap(), b"old binary");
    assert!(!has_mark(&install.data_dir));
    assert!(update_dir.join(KEPT_DIR).is_dir());
    assert!(!update_dir.join(RETIRED_DIR).exists());
    assert!(!update_dir.join(STAGING_DIR).exists());
}

#[test]
fn an_incomplete_kept_copy_yields_to_the_older_one() {
    let install = installed();
    let update_dir = &install.update_dir;
    let kept = update_dir.join(KEPT_DIR);

    keep(&install, "v0.1.0");
    fs::write(&install.binary, b"new binary").unwrap();
    fs::rename(&kept, update_dir.join(RETIRED_DIR)).unwrap();
    fs::create_dir(&kept).unwrap();
    fs::write(kept.join(KEPT_BINARY), b"half").unwrap();

    let report = roll_back(&install).unwrap();

    assert!(report.starts_with("rolled back to v0.1.0"), "{report}");
    assert_eq!(fs::read(&install.binary).unwrap(), b"old binary");
    assert!(kept_record(update_dir).contains("v0.1.0"));
    assert!(!update_dir.join(RETIRED_DIR).exists());
    assert!(!update_dir.join(STAGING_DIR).exists());
}

fn mark_in_wal_only(data_dir: &Path) {
    let (conn, _) = open_writer(&data_dir.join(DATABASE_FILE)).unwrap();

    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
        .unwrap();
    conn.execute_batch("CREATE TABLE after_update (x INTEGER)")
        .unwrap();
    drop(conn);
}

fn aside_of(data_dir: &Path) -> PathBuf {
    fs::read_dir(data_dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("markhor.sqlite3.before-restore-")
        })
        .unwrap()
}

#[test]
fn restore_keeps_a_live_database_and_folds_a_left_wal_aside() {
    let install = installed();
    let wal = install.data_dir.join(format!("{DATABASE_FILE}-wal"));

    keep(&install, "v0.1.0");
    mark_in_wal_only(&install.data_dir);
    assert!(fs::metadata(&wal).unwrap().len() > 0);

    roll_back(&install).unwrap();

    let aside = aside_of(&install.data_dir);

    assert!(!wal.exists(), "a stale WAL must not meet the restore");
    assert!(install.data_dir.join(DATABASE_FILE).is_file());
    assert!(!PathBuf::from(format!("{}-wal", aside.display())).exists());
    assert!(!has_mark(&install.data_dir));

    let kept_aside = Connection::open_with_flags(&aside, read_only_flags()).unwrap();
    let marks: i64 = kept_aside
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name = 'after_update'",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(marks, 1, "the WAL was folded into the kept copy");
}
