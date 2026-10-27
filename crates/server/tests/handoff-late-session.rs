#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use zenro_adapter_fake::Script;
use zenro_contract::adapter::TurnEndStatus;
use zenro_contract::block::{ConversationList, ConversationStatus};
use zenro_contract::command::CommandStatus;
use zenro_contract::harness::Harness;
use zenro_contract::reconcile::Reconciled;

use support::accounts::say;
use support::flow::{create_conversation, send_new, wait_status};
use support::handoff::{pick_fresh, start};
use support::recovery::database;
use support::server::TestServer;

fn watermark(dir: &std::path::Path) -> i64 {
    database(dir)
        .query_row(
            "SELECT last_ordinal FROM chat_sessions WHERE harness = 'claude'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

#[tokio::test]
async fn an_old_session_settling_late_does_not_move_a_fresh_sessions_watermark() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "[fake:reconcile=hang] first, on session A").await;
    assert_eq!(pick_fresh(&client, chat, "claude").await.status, 200);

    /* session B starts, then the agent rejects its first prompt */
    agents.claude.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("rejected")),
    );

    let second = send_new(&client, chat, "first, on session B").await;

    wait_status(&client, chat, second, CommandStatus::Failed).await;
    server.stop();

    assert_eq!(watermark(dir.path()), 0, "session B has seen nothing");

    let db = database(dir.path());

    db.execute(
        "UPDATE command_states SET status = 'dispatch_unknown' WHERE command_id IN (
             SELECT command_id FROM receipts WHERE text LIKE '%session A%')",
        [],
    )
    .unwrap();
    db.execute(
        "DELETE FROM blocks WHERE kind = 'run_status' AND text IS NULL AND run_id IN (
             SELECT d.run_id FROM run_dispatches d JOIN receipts r ON r.command_id = d.command_id
             WHERE r.text LIKE '%session A%')",
        [],
    )
    .unwrap();

    let server = TestServer::start_harnesses(
        dir.path(),
        vec![
            (Harness::Claude, agents.claude.clone()),
            (Harness::Codex, agents.codex.clone()),
            (Harness::Opencode, agents.opencode.clone()),
        ],
    );
    let client = server.client();
    let started = Instant::now();

    while agents.claude.reconciles().is_empty() {
        assert!(started.elapsed() < Duration::from_secs(15), "no reconcile");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    agents.claude.answer_hanging(Reconciled::Completed {
        evidence: "late".to_owned(),
        text: Some("old answer".to_owned()),
    });

    loop {
        let list: ConversationList = client.get("/v1/conversations").await.json();

        if list.conversations[0].status != ConversationStatus::NeedsAttention {
            break;
        }

        assert!(started.elapsed() < Duration::from_secs(15), "unsettled");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    server.stop();

    assert_eq!(
        watermark(dir.path()),
        0,
        "the old session's answer must not mark session B as having seen anything"
    );
}
