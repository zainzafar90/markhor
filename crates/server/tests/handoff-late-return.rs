#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::Script;
use markhor_contract::block::{ConversationList, ConversationStatus};
use markhor_contract::reconcile::Reconciled;

use support::accounts::say;
use support::control::resume;
use support::flow::{create_conversation, send_new};
use support::handoff::{pick, restart_unknown, start};
use support::transfer_moves::wait_starts;
use support::until::{until, until_async};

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

    let server = restart_unknown(
        dir.path(),
        &agents,
        "UPDATE command_states SET status = 'dispatch_unknown' WHERE command_id IN (
             SELECT command_id FROM run_dispatches WHERE harness = 'claude')",
        "DELETE FROM blocks WHERE kind = 'run_status' AND run_id IN (
             SELECT run_id FROM run_dispatches WHERE harness = 'claude')",
    );
    let client = server.client();

    until(Duration::from_secs(15), "no reconcile was asked", || {
        !agents.claude.reconciles().is_empty()
    })
    .await;

    agents.claude.answer_hanging(Reconciled::Completed {
        evidence: "late".to_owned(),
        text: Some("the old answer".to_owned()),
    });

    until_async(
        Duration::from_secs(15),
        "stayed needs attention",
        || async {
            let list: ConversationList = client.get("/v1/conversations").await.json();

            list.conversations[0].status != ConversationStatus::NeedsAttention
        },
    )
    .await;

    let list: ConversationList = client.get("/v1/conversations").await.json();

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
