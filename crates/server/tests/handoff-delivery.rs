#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Script;
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::block::ConversationList;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;

use support::accounts::say;
use support::client::Client;
use support::control::resume;
use support::flow::{create_conversation, send_new, wait_status};
use support::handoff::{pick, start};

async fn switching(client: &Client, chat: ConversationId) -> bool {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
        .iter()
        .find(|each| each.conversation_id == chat)
        .unwrap()
        .pending_switch
        .is_some()
}

#[tokio::test]
async fn a_session_that_started_but_never_got_the_prompt_is_briefed_again_on_the_next_send() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "the earlier question").await;
    assert_eq!(pick(&client, chat, "codex").await.status, 200);

    /* the session exists, then the run fails with nothing from the agent */
    agents.codex.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("rejected the prompt")),
    );

    let first = send_new(&client, chat, "carry on").await;

    wait_status(&client, chat, first, CommandStatus::Failed).await;

    assert!(
        switching(&client, chat).await,
        "the brief was never delivered"
    );

    assert_eq!(resume(&client, chat).await, 200);

    let second = send_new(&client, chat, "carry on again").await;

    wait_status(&client, chat, second, CommandStatus::Completed).await;

    let starts = agents.codex.starts();

    assert_eq!(starts.len(), 2);
    assert!(starts[0].text.contains("the earlier question"));
    assert!(
        starts[1].text.contains("the earlier question"),
        "the retry carries the brief again: {}",
        starts[1].text
    );
    assert!(!switching(&client, chat).await, "delivered at last");
}
