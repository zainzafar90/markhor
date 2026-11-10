#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::update::attempt::{pending, record, settle};
use crate::update::install_outcome::restore_if_unchanged;
use crate::update::rollback_keep::{
    KEPT_BINARY, KEPT_DIR, KEPT_RECORD, Kept, RETIRED_DIR, promote_kept, restore_older,
    stage_previous,
};
use crate::update::rollback_restore::roll_back_installed;
use crate::update::rollback_tests::{Install, installed, keep};
use crate::update::state;

/* v0.1.0 saved, v0.2.0 running, v0.3.0 attempted */
fn mid_update() -> Install {
    let install = installed();
    let running = Kept {
        version: "v0.2.0".to_owned(),
        binary: install.binary.clone(),
    };

    keep(&install, "v0.1.0");
    fs::write(&install.binary, b"v2 binary").unwrap();
    stage_previous(&install.data_dir, &install.update_dir, &running).unwrap();
    promote_kept(&install.update_dir).unwrap();
    record(&install.update_dir, "v0.3.0").unwrap();

    install
}

fn kept_version(install: &Install) -> String {
    let kept = install.update_dir.join(KEPT_DIR);

    assert!(!install.update_dir.join(RETIRED_DIR).exists());

    fs::read_to_string(kept.join(KEPT_RECORD)).unwrap()
}

#[test]
fn a_failed_install_brings_back_the_older_version() {
    let install = mid_update();

    restore_older(&install.update_dir).unwrap();

    assert!(kept_version(&install).contains("v0.1.0"));
    assert_eq!(
        fs::read(install.update_dir.join(KEPT_DIR).join(KEPT_BINARY)).unwrap(),
        b"old binary"
    );
}

#[test]
fn the_next_start_keeps_one_generation_either_way() {
    let landed = mid_update();
    let missed = mid_update();

    settle(&landed.update_dir, Some("v0.3.0"));
    settle(&missed.update_dir, Some("v0.2.0"));

    assert!(kept_version(&landed).contains("v0.2.0"));
    assert!(kept_version(&missed).contains("v0.1.0"));
}

#[test]
fn rollback_after_an_unsettled_failed_update_goes_to_the_older_version() {
    let install = mid_update();
    let report = roll_back_installed(&install.data_dir, &install.binary, Some("v0.2.0")).unwrap();

    assert!(report.starts_with("rolled back to v0.1.0"), "{report}");
    assert_eq!(fs::read(&install.binary).unwrap(), b"old binary");
}

#[test]
fn an_installer_that_may_have_replaced_the_binary_keeps_both_versions() {
    let install = mid_update();

    fs::write(&install.binary, b"v3 binary").unwrap();

    assert!(restore_if_unchanged(&install.update_dir, &install.binary).is_err());
    assert!(install.update_dir.join(RETIRED_DIR).exists());
    assert!(pending(&install.update_dir));

    settle(&install.update_dir, Some("v0.3.0"));
    assert!(kept_version(&install).contains("v0.2.0"));
}

#[test]
fn an_installer_that_left_the_binary_alone_restores_at_once() {
    let install = mid_update();

    restore_if_unchanged(&install.update_dir, &install.binary).unwrap();

    assert!(kept_version(&install).contains("v0.1.0"));
    assert!(!pending(&install.update_dir));
}

#[test]
fn a_failed_settle_reports_it_and_keeps_the_attempt() {
    let install = mid_update();
    let locked = install.update_dir.join(RETIRED_DIR);

    fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();

    let settled = settle(&install.update_dir, Some("v0.3.0"));

    fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();

    assert!(
        matches!(settled, state::Install::Failed { .. }),
        "{settled:?}"
    );
    assert!(pending(&install.update_dir));
    assert_eq!(
        settle(&install.update_dir, Some("v0.3.0")),
        state::Install::Updated {
            version: "v0.3.0".into()
        }
    );
    assert!(kept_version(&install).contains("v0.2.0"));
}
