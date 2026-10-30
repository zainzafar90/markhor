#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Point, Script};
use markhor_contract::command::CommandStatus;

use support::checkpoint::{latest_start, rig, row_of, write};
use support::control::reached;
use support::flow::{send_new, wait_status};

fn slow_snapshot(dir: &std::path::Path) {
    let found = std::process::Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .unwrap();

    assert!(found.status.success());

    let real = String::from_utf8(found.stdout).unwrap();
    let real = real.trim().replace('\'', "'\\''");
    let bin = dir.join("slow-git");

    std::fs::create_dir(&bin).unwrap();
    std::fs::write(
        bin.join("git"),
        format!("#!/bin/sh\nif [ \"$1\" = write-tree ]; then sleep 3; fi\nexec '{real}' \"$@\"\n"),
    )
    .unwrap();
    std::fs::set_permissions(bin.join("git"), std::fs::Permissions::from_mode(0o755)).unwrap();

    let previous = std::env::var_os("PATH").unwrap();
    let mut paths = vec![bin];

    paths.extend(std::env::split_paths(&previous));

    /* SAFETY: the only test in this process, set before any thread reads it */
    unsafe {
        std::env::set_var("PATH", std::env::join_paths(paths).unwrap());
    }
}

#[tokio::test]
async fn a_three_second_snapshot_never_holds_the_turn_past_two_seconds_and_reads_missing() {
    let dir = tempfile::tempdir().unwrap();

    slow_snapshot(dir.path());

    let rig = rig(dir.path()).await;

    write(&rig.repo, "slow.txt", "takes a while to hash\n");

    rig.adapter.push_script(
        Script::new()
            .session()
            .text("go")
            .barrier(Point::MidStream)
            .completed(),
    );
    rig.barriers.arm(Point::MidStream);

    let started = Instant::now();
    let command = send_new(&rig.client, rig.chat, "go").await;

    reached(&rig.barriers, Point::MidStream).await;

    let waited = started.elapsed();
    let run = latest_start(&rig.server.data_dir);

    rig.barriers.release(Point::MidStream);
    wait_status(&rig.client, rig.chat, command, CommandStatus::Completed).await;

    let start = row_of(dir.path(), run, "start");

    assert_eq!(start.status, "missing");
    assert_eq!(start.reason.as_deref(), Some("timed_out"));
    assert!(
        waited < Duration::from_millis(2_800),
        "the agent started after {waited:?}, behind the 3 s snapshot"
    );

    /* the slow capture finished in the background and filled the index */
    assert_eq!(row_of(dir.path(), run, "end").status, "ready");
}
