#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::json;
use support::mcp::McpWorld;
use support::mcp_chats::{child_of, create_in, lead_in, start_with_lead};
use support::workspace::home;
use zenro_contract::harness::Harness;

/* git runs this while it makes the worktree, so the test can act in that gap */
fn hold_worktree_add(repo: &Path, marks: &Path) {
    let hook = repo.join(".git/hooks/post-checkout");
    let script = format!(
        "#!/bin/sh\necho run >> '{calls}'\ntouch '{started}'\nwhile [ ! -f '{release}' ]; do sleep 0.05; done\n",
        calls = marks.join("calls").display(),
        started = marks.join("started").display(),
        release = marks.join("release").display(),
    );

    std::fs::write(&hook, script).unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
}

async fn started(marks: &Path) {
    let deadline = Instant::now() + Duration::from_secs(10);

    while !marks.join("started").exists() {
        assert!(Instant::now() < deadline, "the worktree was never made");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn hook_runs(marks: &Path) -> usize {
    std::fs::read_to_string(marks.join("calls")).map_or(0, |text| text.lines().count())
}

/* what a refused create must not leave behind: a folder or a branch */
fn leftovers(repo: &Path) -> Vec<String> {
    let folders = repo.join(".zenro-worktrees");
    let mut found: Vec<String> = std::fs::read_dir(&folders)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    let branches = std::process::Command::new("git")
        .current_dir(repo)
        .args(["branch", "--list", "zenro/*"])
        .output()
        .unwrap();

    found.extend(
        String::from_utf8_lossy(&branches.stdout)
            .lines()
            .map(str::to_owned),
    );
    found
}

fn chat_count(world: &McpWorld) -> i64 {
    world
        .database()
        .query_row("SELECT COUNT(*) FROM agent_creations", [], |row| row.get(0))
        .unwrap()
}

#[tokio::test]
async fn a_create_that_commits_after_the_switch_off_is_refused() {
    let world = McpWorld::start_with(&[Harness::Opencode]).await;
    let lead = lead_in(&world, "full_access").await;
    let marks = tempfile::tempdir().unwrap();

    hold_worktree_add(&home(&world.server).join("site"), marks.path());

    let create = lead
        .mcp
        .call("create_chat", create_in("k1", "opencode", "worktree"));
    let switch_off = async {
        started(marks.path()).await;
        world.set_tools(false).await;
        std::fs::write(marks.path().join("release"), "").unwrap();
    };
    let (made, ()) = tokio::join!(create, switch_off);

    assert!(made.is_error, "{}", made.text);
    assert_eq!(chat_count(&world), 0);
    assert_eq!(
        leftovers(&home(&world.server).join("site")),
        Vec::<String>::new()
    );
    world.server.stop();
}

#[tokio::test]
async fn a_create_from_before_an_off_and_on_cycle_is_still_refused() {
    let world = McpWorld::start_with(&[Harness::Opencode]).await;
    let lead = lead_in(&world, "full_access").await;
    let marks = tempfile::tempdir().unwrap();

    hold_worktree_add(&home(&world.server).join("site"), marks.path());

    let create = lead
        .mcp
        .call("create_chat", create_in("k1", "opencode", "worktree"));
    let cycle = async {
        started(marks.path()).await;
        world.set_tools(false).await;
        world.set_tools(true).await;
        std::fs::write(marks.path().join("release"), "").unwrap();
    };
    let (made, ()) = tokio::join!(create, cycle);

    assert!(made.is_error, "{}", made.text);
    assert_eq!(chat_count(&world), 0);
    world.server.stop();
}

#[tokio::test]
async fn a_create_that_waited_its_turn_across_a_switch_off_makes_no_worktree() {
    let world = McpWorld::start_with(&[Harness::Opencode]).await;
    let lead = lead_in(&world, "full_access").await;
    let marks = tempfile::tempdir().unwrap();

    hold_worktree_add(&home(&world.server).join("site"), marks.path());

    /* two creates in flight: one holds the create lock in the worktree step, one waits behind it */
    let first = lead
        .mcp
        .call("create_chat", create_in("k1", "opencode", "worktree"));
    let second = lead
        .mcp
        .call("create_chat", create_in("k2", "opencode", "worktree"));
    let switch_off = async {
        started(marks.path()).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        world.set_tools(false).await;
        std::fs::write(marks.path().join("release"), "").unwrap();
    };
    let (one, two, ()) = tokio::join!(first, second, switch_off);

    assert!(one.is_error && two.is_error, "{} / {}", one.text, two.text);
    assert_eq!(hook_runs(marks.path()), 1);
    assert_eq!(
        leftovers(&home(&world.server).join("site")),
        Vec::<String>::new()
    );
    world.server.stop();
}

#[tokio::test]
async fn a_wait_ends_with_a_refusal_when_the_tools_are_switched_off() {
    let (world, lead) = start_with_lead().await;
    let child = child_of(&lead, "k1", "[fake:hang] hold").await;
    let wait = lead.mcp.call(
        "wait_for_turn",
        json!({ "chat_id": child, "timeout_seconds": 30 }),
    );
    let switch_off = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        world.set_tools(false).await;
    };
    let started = Instant::now();
    let (waited, ()) = tokio::join!(wait, switch_off);

    assert!(waited.is_error, "{}", waited.text);
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(!waited.text.contains("hold"), "{}", waited.text);
    world.server.stop();
}

#[tokio::test]
async fn a_wait_from_before_an_off_and_on_cycle_does_not_return_child_output() {
    let (world, lead) = start_with_lead().await;
    let child = child_of(&lead, "k1", "[fake:hang] hold").await;
    let wait = lead.mcp.call(
        "wait_for_turn",
        json!({ "chat_id": child, "timeout_seconds": 30 }),
    );
    let cycle = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        world.set_tools(false).await;
        world.set_tools(true).await;
    };
    let (waited, ()) = tokio::join!(wait, cycle);

    assert!(waited.is_error, "{}", waited.text);
    world.server.stop();
}
