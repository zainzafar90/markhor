#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use support::accounts::say;
use support::client::Client;
use support::flow::create_conversation;
use support::handoff::{pick, start};
use zenro_contract::ids::ConversationId;

async fn set_mode(client: &Client, chat: ConversationId, mode: &str) {
    let reply = client
        .post(
            &format!("/v1/conversations/{chat}/settings"),
            &json!({ "permission_mode": mode }),
        )
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
}

/* Claude on full access, handed to Codex, then lowered by hand */
async fn lowered_after_a_pick(client: &Client) -> ConversationId {
    let chat = create_conversation(client).await;

    set_mode(client, chat, "full_access").await;
    say(client, chat, "hello").await;

    let to_codex = pick(client, chat, "codex").await;

    assert_eq!(to_codex.status, 200, "{}", to_codex.body);
    set_mode(client, chat, "ask").await;

    chat
}

#[tokio::test]
async fn a_later_pick_never_raises_permissions_the_person_lowered_after_an_earlier_pick() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _agents) = start(dir.path());
    let client = server.client();
    let chat = lowered_after_a_pick(&client).await;
    let onward = pick(&client, chat, "opencode").await;

    assert_eq!(onward.status, 200, "{}", onward.body);
    assert_eq!(
        onward.value()["switched"]["controls"]["permission_mode"],
        "ask"
    );
}

#[tokio::test]
async fn picking_the_first_agent_back_does_not_restore_a_higher_mode_than_the_person_chose() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _agents) = start(dir.path());
    let client = server.client();
    let chat = lowered_after_a_pick(&client).await;
    let back = pick(&client, chat, "claude").await;

    assert_eq!(back.status, 200, "{}", back.body);
    assert_eq!(
        back.value()["switched"]["controls"]["permission_mode"],
        "ask"
    );
}
