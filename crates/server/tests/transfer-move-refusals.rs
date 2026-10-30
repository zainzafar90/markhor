#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Point, Script};
use markhor_contract::command::CommandStatus;
use serde_json::{Value, json};

use support::flow::{create_conversation, journal, send_new, wait_status};
use support::transfer_moves::{chat_of, local, peer, preview, start_move, wait_move};
use support::transfer_world::{move_world, pushed_chat};
use support::workspace::{git, new_chat};

fn reasons(shown: &Value) -> Vec<&str> {
    shown["refusals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|each| each["reason"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn a_running_turn_refuses_the_move_with_its_reason_and_locks_nothing() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let chat = create_conversation(&hub).await;
    let barriers = world.hub_adapter.barriers();

    barriers.arm(Point::MidStream);
    world.hub_adapter.push_script(
        Script::new()
            .session()
            .text("working")
            .barrier(Point::MidStream)
            .completed(),
    );

    let running = send_new(&hub, chat, "long task").await;

    barriers.wait_reached(Point::MidStream).await;

    let shown = preview(&hub, chat, local(), peer("mac")).await;

    assert_eq!(reasons(&shown), ["run_active"], "{shown}");

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let failed = wait_move(&hub, transfer, &["failed", "committed"]).await;

    assert_eq!(failed["state"], "failed", "{failed}");
    assert!(
        failed["reason"]
            .as_str()
            .unwrap()
            .contains("turn is running")
    );

    barriers.release(Point::MidStream);
    wait_status(&hub, chat, running, CommandStatus::Completed).await;

    let after = send_new(&hub, chat, "sends still work").await;

    wait_status(&hub, chat, after, CommandStatus::Completed).await;
}

#[tokio::test]
async fn a_repo_missing_on_the_target_is_refused_with_add_this_repo_there_first() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let (chat, _) = pushed_chat(&world, 1).await;

    mac.post(
        &format!("/v1/projects/{}/remove", world.mac_project),
        &json!({}),
    )
    .await;

    let shown = preview(&hub, chat, local(), peer("mac")).await;

    assert_eq!(reasons(&shown), ["project_missing"], "{shown}");
    assert_eq!(shown["folder"]["state"], "missing");
    assert!(
        shown["refusals"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Add this repo on mac first")
    );

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let failed = wait_move(&hub, transfer, &["failed", "committed"]).await;

    assert_eq!(failed["state"], "failed", "{failed}");
    assert!(chat_of(&hub, chat).await.unwrap()["chat_move"].is_null());
}

#[tokio::test]
async fn a_branch_that_was_never_pushed_is_refused_so_the_target_never_checks_out_nothing() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let (chat, created) = new_chat(&hub, world.hub_project, "worktree").await;
    let chat_folder = created.value()["cwd"].as_str().unwrap().to_owned();
    let command = send_new(&hub, chat, "hi").await;

    wait_status(&hub, chat, command, CommandStatus::Completed).await;

    let shown = preview(&hub, chat, local(), peer("mac")).await;

    assert_eq!(reasons(&shown), ["branch_not_on_remote"], "{shown}");
    assert!(
        git(
            std::path::Path::new(&chat_folder),
            &["status", "--porcelain"]
        )
        .is_empty()
    );
}

#[tokio::test]
async fn a_target_that_is_asleep_means_nothing_was_moved_and_the_source_stays_usable() {
    let world = move_world().await;
    let support::hub::Hub { hub, mac } = world.hub;
    let client = hub.client();
    let chat = create_conversation(&client).await;
    let before = journal(&client).await;

    mac.crash();

    let body = json!({ "conversation_id": chat, "source": local(), "target": peer("mac") });
    let refused = client.post("/v1/transfers/preview", &body).await;

    assert_eq!(refused.status, 503, "{}", refused.body);
    assert!(
        refused.value()["message"]
            .as_str()
            .unwrap()
            .contains("offline or asleep")
    );
    assert!(
        refused.value()["message"]
            .as_str()
            .unwrap()
            .contains("nothing was moved")
    );

    let (transfer, _) = start_move(&client, chat, local(), peer("mac")).await;
    let failed = wait_move(&client, transfer, &["failed", "committed"]).await;

    assert_eq!(failed["state"], "failed", "{failed}");
    assert!(
        failed["reason"]
            .as_str()
            .unwrap()
            .contains("nothing was moved")
    );
    assert_eq!(
        journal(&client).await,
        before,
        "the source journal is untouched"
    );

    let command = send_new(&client, chat, "still works").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;
}
