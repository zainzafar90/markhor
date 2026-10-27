#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::accounts::{accounts, added, chat_on, say, start};
use support::flow::create_conversation;
use zenro_contract::warm::WarmChatsReply;

async fn parked(client: &support::client::Client) -> Vec<zenro_contract::ids::ConversationId> {
    let reply: WarmChatsReply = client.get("/v1/settings/warm-chats").await.json();

    reply.warm
}

#[tokio::test]
async fn an_account_that_signs_out_ends_the_agents_parked_for_it_and_no_others() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let folder = account["folder"].as_str().unwrap();
    let marker = format!("{folder}/signed-in");

    std::fs::write(&marker, "").unwrap();
    accounts(&client, true).await;

    let on_account = chat_on(&client, "claude", account["account_id"].as_str().unwrap()).await;
    let on_default = create_conversation(&client).await;

    say(&client, on_account, "one").await;
    say(&client, on_default, "two").await;

    assert_eq!(parked(&client).await.len(), 2);

    std::fs::remove_file(&marker).unwrap();
    accounts(&client, true).await;

    assert_eq!(parked(&client).await, vec![on_default]);
    world.server.stop();
}

#[tokio::test]
async fn a_chat_parked_after_the_sign_out_was_seen_ends_at_the_next_signed_out_check() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap();

    accounts(&client, true).await;

    let chat = chat_on(&client, "claude", id).await;

    say(&client, chat, "one").await;
    assert_eq!(parked(&client).await, vec![chat]);

    accounts(&client, true).await;

    assert!(parked(&client).await.is_empty());
    world.server.stop();
}

#[tokio::test]
async fn removing_an_account_ends_the_agents_parked_for_its_archived_chats() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap();
    let chat = chat_on(&client, "claude", id).await;

    say(&client, chat, "one").await;
    assert_eq!(parked(&client).await, vec![chat]);

    client
        .post(
            &format!("/v1/conversations/{chat}/archive"),
            &serde_json::json!({}),
        )
        .await;
    support::accounts::remove(&client, id).await;

    assert!(parked(&client).await.is_empty());
    world.server.stop();
}
