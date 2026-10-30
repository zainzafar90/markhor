#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use serde_json::json;

use support::flow::create_conversation;
use support::schedule::{
    chat_target, create_task, every_body, move_clock, new_chat_target, wait_runs,
};
use support::server::TestServer;
use support::workspace::{home, make_repo, open_project};

const TASK: &str = "01920000-0000-7000-8000-00000000d001";
const STEP: i64 = 15 * 60;

async fn next_run(
    client: &support::client::Client,
    barriers: &Barriers,
    count: usize,
) -> serde_json::Value {
    move_clock(barriers, STEP);

    let runs = wait_runs(client, TASK, count).await;
    let newest = runs[0].clone();

    if newest["state"] != "skipped" {
        support::schedule::wait_state(client, TASK, "done").await;
    }

    support::schedule::runs(client, TASK).await[0].clone()
}

#[tokio::test]
async fn a_task_past_forty_eight_runs_in_a_day_is_refused_not_cut() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;

    for count in 1..=48 {
        let run = next_run(&client, &barriers, count).await;

        assert_eq!(run["state"], "done", "run {count}");
    }

    let refused = next_run(&client, &barriers, 49).await;

    assert_eq!(refused["state"], "skipped");
    assert_eq!(refused["reason"], "daily run cap");
    assert_eq!(adapter.starts().len(), 48);
}

#[tokio::test]
async fn a_worktree_task_keeps_five_worktrees_and_skips_the_sixth_run() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let project = open_project(&client, &make_repo(&home(&server).join("site"))).await;
    let mut target = new_chat_target(&project.to_string());

    target["mode"] = json!("worktree");
    create_task(&client, &every_body(TASK, target, 15)).await;

    for count in 1..=5 {
        let run = next_run(&client, &barriers, count).await;

        assert_eq!(run["state"], "done", "run {count}");
    }

    let sixth = next_run(&client, &barriers, 6).await;

    assert_eq!(sixth["state"], "skipped");
    assert_eq!(sixth["reason"], "worktree limit");
}
