use std::fs::File;
use std::path::Path;
use std::time::{Duration, SystemTime};

use markhor_contract::harness::Harness;

use super::tests::{entry, request};
use super::*;

fn stamp_at(path: &Path, seconds: u64) {
    let file = File::options()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();

    file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds))
        .unwrap();
}

#[test]
fn an_edited_claude_tool_or_settings_file_never_reuses_the_agent() {
    let work = tempfile::tempdir().unwrap();
    let config = tempfile::tempdir().unwrap();
    let mut base = request();

    base.cwd = work.path().display().to_string();
    base.spawn.config_dir = Some(config.path().to_path_buf());
    std::fs::create_dir(work.path().join(".claude")).unwrap();

    let watched = [
        work.path().join(".mcp.json"),
        work.path().join(".claude/settings.json"),
        work.path().join(".claude/settings.local.json"),
        config.path().join("settings.json"),
    ];

    for path in &watched {
        stamp_at(path, 1_000);
    }

    let warm = entry(WarmFingerprint::of(Harness::Claude, &base));
    let same = WarmFingerprint::of(Harness::Claude, &base);

    assert!(can_reuse(Some(&warm), &same, true));

    for path in &watched {
        stamp_at(path, 2_000);

        let next = WarmFingerprint::of(Harness::Claude, &base);

        assert!(!can_reuse(Some(&warm), &next, true), "{path:?}");

        stamp_at(path, 1_000);
    }
}

#[test]
fn a_new_claude_tool_file_never_reuses_the_agent() {
    let work = tempfile::tempdir().unwrap();
    let mut base = request();

    base.cwd = work.path().display().to_string();
    base.spawn.config_dir = Some(work.path().join("config"));

    let warm = entry(WarmFingerprint::of(Harness::Claude, &base));

    stamp_at(&work.path().join(".mcp.json"), 1_000);

    let next = WarmFingerprint::of(Harness::Claude, &base);

    assert!(!can_reuse(Some(&warm), &next, true));
}

#[test]
fn another_harness_ignores_claude_files() {
    let work = tempfile::tempdir().unwrap();
    let mut base = request();

    base.cwd = work.path().display().to_string();

    let warm = entry(WarmFingerprint::of(Harness::Codex, &base));

    stamp_at(&work.path().join(".mcp.json"), 1_000);

    let next = WarmFingerprint::of(Harness::Codex, &base);

    assert!(can_reuse(Some(&warm), &next, true));
}
