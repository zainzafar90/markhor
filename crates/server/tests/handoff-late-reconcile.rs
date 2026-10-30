#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::block::ConversationList;
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::reconcile::Reconciled;

use support::control::resume;
use support::flow::{create_conversation, send_new, wait_status};
use support::handoff::{pick, start};
use support::recovery::hanging_prompt;
use support::server::TestServer;
use support::transfer_moves::wait_starts;

#[tokio::test]
async fn an_old_agents_late_answer_neither_advances_nor_spends_the_newer_switch() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let old = send_new(&client, chat, &hanging_prompt("hang", false)).await;

    wait_status(&client, chat, old, CommandStatus::Running).await;
    server.crash();

    let server = TestServer::start_harnesses(
        dir.path(),
        vec![
            (Harness::Claude, agents.claude.clone()),
            (Harness::Codex, agents.codex.clone()),
            (Harness::Opencode, agents.opencode.clone()),
        ],
    );
    let client = server.client();

    wait_status(&client, chat, old, CommandStatus::DispatchUnknown).await;
    assert_eq!(pick(&client, chat, "codex").await.status, 200);

    /* Claude's answer arrives after the person already moved to Codex */
    agents.claude.answer_hanging(Reconciled::Completed {
        evidence: "late".to_owned(),
        text: Some("the old answer".to_owned()),
    });
    wait_status(&client, chat, old, CommandStatus::Completed).await;

    let list: ConversationList = client.get("/v1/conversations").await.json();
    let summary = list
        .conversations
        .iter()
        .find(|each| each.conversation_id == chat)
        .unwrap();

    assert!(
        summary.pending_switch.is_some(),
        "Codex's brief is still owed"
    );
    assert_eq!(resume(&client, chat).await, 200);

    send_new(&client, chat, "carry on").await;

    /* the brief quotes the old hanging prompt, so the fake never finishes this turn */
    assert!(wait_starts(&agents.codex, 1).await);

    let sent = agents.codex.starts();

    assert!(
        sent[0].text.contains("Earlier conversation"),
        "the first Codex message carries the brief: {}",
        sent[0].text
    );
}
