#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;
use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter, QUESTION_DIRECTIVE, Script};
use markhor_contract::block::AttentionKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::conversation_outcome::PendingAsk;
use markhor_contract::event::RunEndStatus;

use support::approval::{decide, wait_approval};
use support::binary::markhor_cli;
use support::flow::{create_conversation, send_new, wait_status};
use support::outcome::{
    NEW_CLIENT, completed_chat, failed_chat, interrupted_chat, list_value, outcome, summary,
};
use support::question::wait_question;
use support::server::TestServer;

async fn rebuild(dir: &Path) {
    let args: [&OsStr; 3] = ["rebuild".as_ref(), "--data-dir".as_ref(), dir.as_ref()];

    assert!(markhor_cli(&args).await.status.success());
}

#[tokio::test]
async fn every_run_end_shows_as_the_chats_last_outcome() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let failed = failed_chat(&client, &adapter, "2 of 48 tests failed").await;
    let interrupted = interrupted_chat(&client, &adapter).await;
    let completed = completed_chat(&client).await;
    let fresh = create_conversation(&client).await;
    let expected = [
        (failed, Some((RunEndStatus::Failed, Some("Agent error")))),
        (
            interrupted,
            Some((RunEndStatus::Interrupted, Some("Stopped"))),
        ),
        (completed, Some((RunEndStatus::Completed, None))),
        (fresh, None),
    ];

    for (id, want) in expected {
        let got = outcome(&client, id).await.map(|o| (o.status, o.reason));

        assert_eq!(got, want.map(|(s, r)| (s, r.map(str::to_owned))), "{id}");
    }

    server.stop();
    rebuild(dir.path()).await;

    let server = TestServer::start(dir.path(), adapter);

    assert_eq!(
        outcome(&server.client(), failed).await.map(|o| o.status),
        Some(RunEndStatus::Failed)
    );
}

#[tokio::test]
async fn a_client_that_does_not_ask_gets_the_old_summary_shape() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    failed_chat(&client, &adapter, "boom").await;
    completed_chat(&client).await;

    let old = list_value(&client, &[]).await;
    let worktrees_only = list_value(
        &client,
        &[("Accept", "application/json; markhor-worktrees=1")],
    )
    .await;
    let new = list_value(&client, &NEW_CLIENT).await;

    for list in [&old, &worktrees_only] {
        for chat in list["conversations"].as_array().unwrap() {
            assert!(chat.get("last_run_outcome").is_none(), "{chat}");
            assert!(chat.get("pending_ask").is_none(), "{chat}");
        }
    }

    assert!(
        new["conversations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|chat| chat.get("last_run_outcome").is_some())
    );
}

#[tokio::test]
async fn a_pending_approval_names_the_tool_never_its_input() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let done = Script::new().completed();
    let secret_input = "API_KEY=hunter2 curl -H 'Authorization: Bearer abc' https://u:pw@host/x";

    adapter.push_script(Script::new().session().approval(
        ["a1", "Bash", secret_input],
        done.clone(),
        done,
    ));

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "needs a yes").await;
    let approval_id = wait_approval(&client, chat).await;
    let waiting = summary(&client, chat).await;

    assert_eq!(waiting.attention, Some(AttentionKind::Approval));
    assert_eq!(
        waiting.pending_ask,
        Some(PendingAsk::Approval {
            approval_id,
            summary: "Run a command".to_owned()
        })
    );
    assert!(
        list_value(&client, &[])
            .await
            .to_string()
            .find("hunter2")
            .is_none()
    );

    assert_eq!(decide(&client, approval_id, "allow").await.status, 200);
    wait_status(&client, chat, command, CommandStatus::Completed).await;
    assert_eq!(summary(&client, chat).await.pending_ask, None);
}

#[tokio::test]
async fn a_pending_question_is_named_and_an_expired_approval_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let done = Script::new().completed();

    adapter.push_script(Script::new().session().approval(
        ["a1", "Bash", "touch x"],
        done.clone(),
        done,
    ));

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let hanging = create_conversation(&client).await;

    send_new(&client, hanging, "pending at crash").await;
    wait_approval(&client, hanging).await;

    let asking = create_conversation(&client).await;

    send_new(&client, asking, &format!("{QUESTION_DIRECTIVE} pick one")).await;

    let question_id = wait_question(&client, asking).await;
    let waiting = summary(&client, asking).await;

    assert_eq!(waiting.attention, Some(AttentionKind::Question));
    assert!(matches!(
        waiting.pending_ask,
        Some(PendingAsk::Question { question_id: id, ref summary }) if id == question_id && !summary.is_empty()
    ));

    server.crash();

    let server = TestServer::start(dir.path(), adapter);
    let expired = summary(&server.client(), hanging).await;

    assert_eq!(expired.pending_ask, None);
    assert_ne!(expired.attention, Some(AttentionKind::Approval));
}
