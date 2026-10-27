#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use zenro_adapter_fake::Script;
use zenro_contract::block::{ConversationList, ConversationStatus};
use zenro_contract::harness::Harness;
use zenro_contract::reconcile::Reconciled;

use support::accounts::say;
use support::control::resume;
use support::flow::{create_conversation, send_new};
use support::handoff::{pick, start};
use support::recovery::database;
use support::server::TestServer;
use support::transfer_moves::wait_starts;

/* the first Claude turn, a Codex turn, and a switch back; then the first turn is
put back to unknown, which is where a late recovery answer would find it */
#[tokio::test]
async fn an_old_run_settled_after_switching_away_and_back_neither_spends_the_new_brief_nor_skips_turns()
 {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "[fake:reconcile=hang] first claude turn").await;
    assert_eq!(pick(&client, chat, "codex").await.status, 200);
    agents
        .codex
        .push_script(Script::new().session().text("codex answer").completed());
    say(&client, chat, "codex turn in between").await;
    assert_eq!(pick(&client, chat, "claude").await.status, 200);
    server.stop();

    let db = database(dir.path());

    db.execute(
        "UPDATE command_states SET status = 'dispatch_unknown' WHERE command_id IN (
             SELECT command_id FROM run_dispatches WHERE harness = 'claude')",
        [],
    )
    .unwrap();
    db.execute(
        "DELETE FROM blocks WHERE kind = 'run_status' AND run_id IN (
             SELECT run_id FROM run_dispatches WHERE harness = 'claude')",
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

    let started = std::time::Instant::now();

    while agents.claude.reconciles().is_empty() {
        assert!(
            started.elapsed() < Duration::from_secs(15),
            "no reconcile was asked"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    agents.claude.answer_hanging(Reconciled::Completed {
        evidence: "late".to_owned(),
        text: Some("the old answer".to_owned()),
    });

    let list: ConversationList = loop {
        let list: ConversationList = client.get("/v1/conversations").await.json();

        if list.conversations[0].status != ConversationStatus::NeedsAttention {
            break list;
        }

        assert!(
            started.elapsed() < Duration::from_secs(15),
            "stayed needs attention"
        );

        tokio::time::sleep(Duration::from_millis(20)).await;
    };

    assert!(
        list.conversations[0].pending_switch.is_some(),
        "the return to Claude still owes its brief"
    );
    assert_eq!(resume(&client, chat).await, 200);
    send_new(&client, chat, "back on claude").await;
    assert!(wait_starts(&agents.claude, 2).await);

    let sent = agents.claude.starts();

    assert!(
        sent[1].text.contains("codex turn in between"),
        "the brief still carries the Codex turn: {}",
        sent[1].text
    );
}
