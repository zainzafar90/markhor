#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Script, Step};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::agent_cli::SignInState;
use markhor_contract::command::CommandStatus;
use markhor_contract::run_end::EndReason;
use markhor_contract::warm::WarmChatsReply;
use support::accounts::{accounts, added, chat_on, say, start};
use support::flow::{create_conversation, send_new, wait_status};

async fn parked(client: &support::client::Client) -> Vec<markhor_contract::ids::ConversationId> {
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

#[tokio::test]
async fn a_run_that_comes_back_signed_out_marks_its_own_account_signed_out() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap();
    let marker = format!("{}/signed-in", account["folder"].as_str().unwrap());

    std::fs::write(&marker, "").unwrap();
    assert_eq!(
        accounts(&client, true).await.accounts[0].sign_in,
        SignInState::SignedIn
    );

    let chat = chat_on(&client, "claude", id).await;

    world.claude.push_script(
        Script::new()
            .step(Step::Emit(AdapterEvent::EndReason(EndReason::SignedOut)))
            .end(TurnEndStatus::Failed, Some("Sign in again")),
    );

    let command = send_new(&client, chat, "go").await;

    wait_status(&client, chat, command, CommandStatus::Failed).await;

    /* no refresh: the cached view must already say so */
    assert_eq!(
        accounts(&client, false).await.accounts[0].sign_in,
        SignInState::SignedOut
    );
    world.server.stop();
}
