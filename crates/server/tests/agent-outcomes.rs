#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use zenro_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::block::BlockKind;
use zenro_contract::command::CommandStatus;
use zenro_contract::run_end::{CONTEXT_LOST_TEXT, EndReason, RunNotice};

use support::control::resume;
use support::flow::{create_conversation, journal, of_type, page, send_new, wait_status};
use support::recovery::{database, hanging_prompt, wait_reconciled};
use support::server::TestServer;
use support::workspace::{home, make_repo, new_chat, open_project};

#[tokio::test]
async fn reconcile_asks_with_the_reference_lines_the_first_turn_really_sent() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let home = home(&server);
    let cards = home.join("samples/cards");

    std::fs::create_dir_all(&cards).unwrap();

    let project = open_project(&client, &make_repo(&home.join("site"))).await;
    let references = json!({ "references": [{ "path": cards }] });

    client
        .post(&format!("/v1/projects/{project}/update"), &references)
        .await;

    let (chat, _) = new_chat(&client, project, "in_folder").await;
    let prompt = hanging_prompt("completed:Done", false);
    let command = send_new(&client, chat, &prompt).await;

    wait_status(&client, chat, command, CommandStatus::Running).await;
    server.crash();

    let server = TestServer::start(dir.path(), adapter.clone());

    wait_reconciled(&server.client()).await;

    let started = &adapter.starts()[0];
    let asked = &adapter.reconciles()[0];

    assert_ne!(started.text, prompt, "the first turn carried reference lines");
    assert_eq!(asked.prompt, started.text, "reconcile looks for what was sent");
    assert_eq!(asked.run_id, started.run_id);
}

#[tokio::test]
async fn a_lost_session_shows_a_notice_and_the_next_turn_starts_fresh() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let first = send_new(&client, chat, "hello").await;

    wait_status(&client, chat, first, CommandStatus::Completed).await;
    adapter.push_script(
        Script::new()
            .step(Step::Emit(AdapterEvent::Notice(RunNotice::context_lost())))
            .end(TurnEndStatus::Failed, Some("fresh session failed to start")),
    );

    let second = send_new(&client, chat, "again").await;

    wait_status(&client, chat, second, CommandStatus::Failed).await;

    let notices: Vec<String> = page(&client, chat)
        .await
        .blocks
        .into_iter()
        .filter_map(|block| match block.kind {
            BlockKind::Notice { text } => Some(text),
            _ => None,
        })
        .collect();
    let resume_id: Option<String> = database(dir.path())
        .query_row("SELECT resume_session_id FROM conversations", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(notices, vec![CONTEXT_LOST_TEXT.to_owned()]);
    assert_eq!(of_type(&journal(&client).await, "run.notice").len(), 1);
    assert_eq!(resume_id, None, "the stale resume id is cleared");

    assert_eq!(resume(&client, chat).await, 200);

    let third = send_new(&client, chat, "third").await;

    wait_status(&client, chat, third, CommandStatus::Completed).await;
    assert!(adapter.starts()[1].resume);
    assert!(!adapter.starts()[2].resume, "no resume of the lost session");
}

#[tokio::test]
async fn a_usage_limit_end_keeps_its_reason_in_the_block_and_journal() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    adapter.push_script(
        Script::new()
            .session()
            .step(Step::Emit(AdapterEvent::EndReason(EndReason::UsageLimit)))
            .end(TurnEndStatus::Failed, Some("Usage limit reached")),
    );

    let command = send_new(&client, chat, "hello").await;

    wait_status(&client, chat, command, CommandStatus::Failed).await;

    let reason = page(&client, chat)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::RunStatus { reason, .. } => Some(reason),
            _ => None,
        });
    let events = journal(&client).await;
    let ended = serde_json::to_value(of_type(&events, "run.ended")[0]).unwrap();

    assert_eq!(reason, Some(Some(EndReason::UsageLimit)));
    assert_eq!(ended["data"]["reason"], "usage_limit");
}
