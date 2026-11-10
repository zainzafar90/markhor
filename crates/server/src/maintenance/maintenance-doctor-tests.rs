#![allow(clippy::unwrap_used)]

use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

use crate::maintenance::doctor_check::{Check, Level, doctor_text, exit_code};
use crate::maintenance::doctor_data::{data_checks, disk_level, schema_check};
use crate::maintenance::doctor_tools::{Probe, tool_checks};
use crate::store::schema::SCHEMA_VERSION;

fn script(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);

    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn level_of<'a>(checks: &'a [Check], name: &str) -> &'a Check {
    checks.iter().find(|c| c.name == name).unwrap()
}

#[test]
fn exit_code_follows_the_worst_level() {
    let pass = Check::pass("a", "ok");
    let warn = Check::warn("b", "hm", "fix");
    let fail = Check::fail("c", "bad", "fix");

    assert_eq!(exit_code(std::slice::from_ref(&pass)), 0);
    assert_eq!(exit_code(&[pass.clone(), warn.clone()]), 2);
    assert_eq!(exit_code(&[warn, fail, pass]), 1);
    assert_eq!(exit_code(&[]), 0);
}

#[test]
fn text_shows_one_line_and_a_fix_hint_per_problem() {
    let text = doctor_text(&[Check::pass("a", "ok"), Check::warn("bb", "hm", "do x")]);

    assert_eq!(text, "[pass] a   ok\n[warn] bb  hm\n           fix: do x");
}

#[test]
fn schema_and_disk_levels() {
    assert_eq!(schema_check(Some(SCHEMA_VERSION)).level, Level::Pass);
    assert_eq!(schema_check(Some(SCHEMA_VERSION - 1)).level, Level::Warn);
    assert_eq!(schema_check(Some(SCHEMA_VERSION + 1)).level, Level::Fail);
    assert_eq!(schema_check(None).level, Level::Warn);
    assert_eq!(disk_level(10 << 30).level, Level::Pass);
    assert_eq!(disk_level(2 << 30).level, Level::Warn);
    assert_eq!(disk_level(1 << 20).level, Level::Fail);
}

#[test]
fn a_token_open_to_others_fails_without_printing_it() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::write(dir.path().join("token"), "s3cret-value").unwrap();
    std::fs::set_permissions(
        dir.path().join("token"),
        std::fs::Permissions::from_mode(0o644),
    )
    .unwrap();

    let checks = data_checks(dir.path());
    let token = level_of(&checks, "token file");

    assert_eq!(token.level, Level::Fail);
    assert!(!doctor_text(&checks).contains("s3cret-value"));

    std::fs::set_permissions(
        dir.path().join("token"),
        std::fs::Permissions::from_mode(0o600),
    )
    .unwrap();

    assert_eq!(
        level_of(&data_checks(dir.path()), "token file").level,
        Level::Pass
    );
}

#[test]
fn a_missing_data_folder_warns_once() {
    let dir = tempfile::tempdir().unwrap();
    let checks = data_checks(&dir.path().join("none"));

    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0].level, Level::Warn);
}

#[test]
fn tools_report_found_missing_slow_and_old() {
    let bin = tempfile::tempdir().unwrap();

    script(bin.path(), "git", "echo 'git version 2.40.0'");
    script(bin.path(), "claude", "sleep 30");
    script(bin.path(), "codex", "echo 'codex-cli 0.1.0'");

    let probe = Probe {
        path: Some(OsString::from(bin.path())),
        deadline: Duration::from_secs(6),
    };
    let checks = tool_checks(&probe);

    assert_eq!(
        level_of(&checks, "git").level,
        Level::Pass,
        "{:?}",
        level_of(&checks, "git")
    );
    assert_eq!(level_of(&checks, "gh").level, Level::Warn);
    assert_eq!(level_of(&checks, "Codex").level, Level::Warn);
    assert!(level_of(&checks, "Codex").message.contains("too old"));
    assert!(
        level_of(&checks, "Claude Code")
            .message
            .contains("did not answer")
    );
    assert!(
        checks
            .iter()
            .any(|c| c.name == "agents" && c.level == Level::Fail)
    );
}

#[test]
fn a_missing_git_fails() {
    let bin = tempfile::tempdir().unwrap();
    let probe = Probe {
        path: Some(OsString::from(bin.path())),
        deadline: Duration::from_secs(6),
    };

    assert_eq!(level_of(&tool_checks(&probe), "git").level, Level::Fail);
}
