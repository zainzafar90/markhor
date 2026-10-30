#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::HANG_DIRECTIVE;
use markhor_contract::command::CommandStatus;
use serde_json::json;
use tokio::process::Command;

use support::binary::spawn_markhor;
use support::flow::{
    command_status, create_conversation, for_command, journal, send_new, wait_status,
};

#[tokio::test]
async fn kill_9_mid_run_reopens_without_loss_duplicates_or_resends() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = spawn_markhor(dir.path()).await;
    let client = first.client.clone();
    let conversation = create_conversation(&client).await;
    let running = send_new(&client, conversation, &format!("{HANG_DIRECTIVE} long")).await;
    let behind = send_new(&client, conversation, "queued behind").await;

    wait_status(&client, conversation, running, CommandStatus::Running).await;
    first.child.kill().await.unwrap();

    let second = spawn_markhor(dir.path()).await;
    let client = second.client.clone();

    assert_eq!(client.token, first.client.token, "token survives restart");
    assert_eq!(
        command_status(&client, conversation, running).await,
        CommandStatus::DispatchUnknown
    );
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        command_status(&client, conversation, behind).await,
        CommandStatus::Queued
    );

    let events = journal(&client).await;

    assert_eq!(for_command(&events, "command.accepted", running), 1);
    assert_eq!(for_command(&events, "command.accepted", behind), 1);
    assert_eq!(
        for_command(&events, "run.started", running),
        1,
        "no automatic resend"
    );
    assert_eq!(for_command(&events, "run.started", behind), 0);
    assert_eq!(for_command(&events, "run.dispatch_unknown", running), 1);

    let resolve = client
        .post(
            &format!("/v1/commands/{running}/resolve"),
            &json!({ "action": "mark_done" }),
        )
        .await;

    assert_eq!(resolve.status, 200);
    wait_status(&client, conversation, behind, CommandStatus::Completed).await;
    assert_eq!(
        for_command(&journal(&client).await, "run.started", behind),
        1
    );
}

#[tokio::test]
async fn sigterm_interrupts_active_runs_and_exits_cleanly() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = spawn_markhor(dir.path()).await;
    let client = first.client.clone();
    let conversation = create_conversation(&client).await;
    let running = send_new(&client, conversation, &format!("{HANG_DIRECTIVE} sigterm")).await;

    wait_status(&client, conversation, running, CommandStatus::Running).await;

    let pid = first.child.id().unwrap().to_string();
    let term = Command::new("kill")
        .args(["-TERM", &pid])
        .status()
        .await
        .unwrap();

    assert!(term.success());

    let exit = tokio::time::timeout(Duration::from_secs(20), first.child.wait())
        .await
        .expect("graceful exit in time")
        .unwrap();

    assert!(exit.success(), "{exit:?}");

    let second = spawn_markhor(dir.path()).await;

    assert_eq!(
        command_status(&second.client, conversation, running).await,
        CommandStatus::Interrupted,
        "graceful stop records the end instead of leaving it unknown"
    );
}
