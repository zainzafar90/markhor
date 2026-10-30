#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Point, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::checkpoint::{Rig, latest_start, rig, write};
use support::control::reached;
use support::flow::{send_new, wait_status};
use support::turn_diff::{diff_ok, patch};

/* loose objects only; the store never packs them */
fn loose_objects(dir: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };

    entries
        .flatten()
        .filter(|entry| entry.file_name().len() == 2)
        .map(|entry| std::fs::read_dir(entry.path()).map_or(0, Iterator::count))
        .sum()
}

fn store_dir(dir: &Path, rig: &Rig) -> std::path::PathBuf {
    dir.join("checkpoints").join(rig.project.to_string())
}

#[tokio::test]
async fn so_far_reads_leave_the_durable_checkpoint_store_alone_and_stay_bounded() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let script = Script::new()
        .session()
        .text("working")
        .barrier(Point::MidStream)
        .end(TurnEndStatus::Completed, None);

    rig.adapter.push_script(script);
    rig.barriers.arm(Point::MidStream);

    let command = send_new(&rig.client, rig.chat, "go").await;

    reached(&rig.barriers, Point::MidStream).await;

    let run = latest_start(dir.path());
    let objects = store_dir(dir.path(), &rig).join("objects");
    let saved = loose_objects(&objects);
    let mut last = json!(null);

    for round in 0..10 {
        write(&rig.repo, "live.txt", &format!("version {round}\n"));
        last = diff_ok(&rig, run, "now").await;
    }

    assert_eq!(loose_objects(&objects), saved, "reads piled objects up");

    let live = std::fs::read_dir(
        store_dir(dir.path(), &rig)
            .join("live")
            .join(rig.chat.to_string()),
    )
    .map_or(0, Iterator::count);

    assert!((1..=8).contains(&live), "{live} scratch snapshots kept");

    let tree = last["tree"].as_str().unwrap();
    let query = format!("path=live.txt&tree={tree}");
    let shown = patch(&rig, run, "now", &query).await;

    assert_eq!(shown.status, 200, "{}", shown.body);
    assert_eq!(
        shown.value()["patch"]["text"],
        "@@ -0,0 +1 @@\n+version 9\n"
    );

    rig.barriers.release(Point::MidStream);
    wait_status(&rig.client, rig.chat, command, CommandStatus::Completed).await;
}
