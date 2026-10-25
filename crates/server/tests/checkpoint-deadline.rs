#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use zenro_adapter_fake::{Point, Script};
use zenro_contract::command::CommandStatus;

use support::checkpoint::{rig, row_of, write};
use support::control::reached;
use support::flow::{send_new, wait_status};
use support::steer::started_run;
use support::workspace::git;

/* the clean filter makes one file take three seconds to save */
fn slow_filter(dir: &std::path::Path) {
    let config = dir.join("slow.gitconfig");

    std::fs::write(&config, "[filter \"slow\"]\n\tclean = sleep 3 && cat\n").unwrap();

    /* SAFETY: the only test in this process, set before any thread reads it */
    unsafe {
        std::env::set_var("GIT_CONFIG_GLOBAL", config);
    }
}

#[tokio::test]
async fn a_three_second_snapshot_never_holds_the_turn_past_two_seconds_and_reads_missing() {
    let dir = tempfile::tempdir().unwrap();

    slow_filter(dir.path());

    let rig = rig(dir.path()).await;

    write(&rig.repo, ".gitattributes", "slow.txt filter=slow\n");
    git(&rig.repo, &["add", ".gitattributes"]);
    git(&rig.repo, &["commit", "-q", "-m", "attrs"]);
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
    let run = started_run(&rig.client, rig.chat).await;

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
