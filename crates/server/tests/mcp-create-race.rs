#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

use markhor_contract::harness::Harness;
use support::mcp::McpWorld;
use support::mcp_chats::{create_in, lead_in, summary};
use support::until::until;
use support::workspace::home;

/* git runs this while it makes the worktree, so the test can act in that gap */
fn hold_worktree_add(repo: &Path, marks: &Path) {
    let hook = repo.join(".git/hooks/post-checkout");
    let script = format!(
        "#!/bin/sh\ntouch '{started}'\nwhile [ ! -f '{release}' ]; do sleep 0.05; done\n",
        started = marks.join("started").display(),
        release = marks.join("release").display(),
    );

    std::fs::write(&hook, script).unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
}

async fn released_once_started(marks: &Path) {
    until(
        Duration::from_secs(10),
        "the worktree was never made",
        || marks.join("started").exists(),
    )
    .await;
}

#[tokio::test]
async fn lowering_the_parent_while_the_worktree_is_made_still_lowers_the_child() {
    let world = McpWorld::start_with(&[Harness::Opencode]).await;
    let lead = lead_in(&world, "full_access").await;
    let marks = tempfile::tempdir().unwrap();

    hold_worktree_add(&home(&world.server).join("site"), marks.path());

    let create = lead
        .mcp
        .call("create_chat", create_in("k1", "opencode", "worktree"));
    let lower = async {
        released_once_started(marks.path()).await;
        world.set_mode(lead.chat, "ask").await;
        std::fs::write(marks.path().join("release"), "").unwrap();
    };
    let (made, ()) = tokio::join!(create, lower);

    if made.is_error {
        world.server.stop();

        return;
    }

    let row = summary(&world, made.json()["chat_id"].as_str().unwrap()).await;

    assert_eq!(row["permission_mode"], "ask", "{row}");
    world.server.stop();
}
