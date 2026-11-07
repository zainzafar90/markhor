#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::adapter::ApprovalAnswer;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::write::ApprovalReply;
use markhor_server::SCHEMA_VERSION;

use support::approval::{approval_status, ask, decide, resolutions, wait_approval};
use support::approval_run::asked;
use support::flow::{create_conversation, journal, send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;

fn grant_state(dir: &std::path::Path) -> String {
    database(dir)
        .query_row("SELECT session_grant FROM approvals", [], |row| row.get(0))
        .unwrap()
}

#[tokio::test]
async fn a_confirmed_session_grant_is_recorded_only_after_the_native_reply() {
    let run = asked(true).await;
    let reply = decide(&run.client, run.approval_id, "allow_session").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        reply.json::<ApprovalReply>().status,
        ApprovalStatus::Allowed,
        "the reply claims only what the server proved"
    );
    wait_status(
        &run.client,
        run.conversation,
        run.command,
        CommandStatus::Completed,
    )
    .await;

    assert_eq!(
        approval_status(&run.client, run.conversation).await,
        ApprovalStatus::AllowedSession
    );
    assert_eq!(
        resolutions(&journal(&run.client).await),
        vec![
            (run.approval_id, ApprovalStatus::Allowed),
            (run.approval_id, ApprovalStatus::AllowedSession),
        ]
    );
    assert_eq!(
        run.adapter.decisions()[0].answer,
        ApprovalAnswer::AllowSession
    );
}

#[tokio::test]
async fn a_failed_native_reply_never_leaves_allowed_session() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let allow = Script::new().text("ran it").completed();
    let deny = Script::new().text("refused").completed();

    adapter.push_script(Script::new().session().approval_rememberable_unconfirmed(
        ask("a1"),
        allow,
        deny,
    ));

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "needs a tool").await;
    let approval_id = wait_approval(&client, conversation).await;

    assert_eq!(
        decide(&client, approval_id, "allow_session").await.status,
        200
    );
    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    assert_eq!(
        approval_status(&client, conversation).await,
        ApprovalStatus::Allowed
    );
    assert_eq!(
        resolutions(&journal(&client).await),
        vec![(approval_id, ApprovalStatus::Allowed)]
    );
    server.stop();
    assert_eq!(grant_state(dir.path()), "requested");
}

#[tokio::test]
async fn a_crash_before_delivery_reads_as_a_plain_allow_and_is_never_replayed() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let done = Script::new().completed();

    adapter.push_script(Script::new().session().approval_rememberable(
        ask("a1"),
        done.clone(),
        done,
    ));

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;

    send_new(&client, conversation, "pending at crash").await;
    wait_approval(&client, conversation).await;
    server.crash();

    /* commit done, delivery never ran */
    database(dir.path())
        .execute_batch("UPDATE approvals SET status = 'allowed', session_grant = 'requested'")
        .unwrap();

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    assert_eq!(
        approval_status(&client, conversation).await,
        ApprovalStatus::Allowed
    );
    assert!(adapter.decisions().is_empty());
    server.stop();
    assert_eq!(grant_state(dir.path()), "unconfirmed");
}

#[tokio::test]
async fn upgrading_v51_reads_old_approvals_as_never_asked_to_remember() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().approval_unanswered(ask("a1")));

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;

    send_new(&client, conversation, "asks").await;
    wait_approval(&client, conversation).await;
    server.stop();

    let conn = database(dir.path());

    conn.execute_batch("ALTER TABLE approvals DROP COLUMN session_grant")
        .unwrap();
    conn.execute_batch("UPDATE environment SET schema_version = 51")
        .unwrap();
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    server.stop();
    assert_eq!(grant_state(dir.path()), "none");
}
