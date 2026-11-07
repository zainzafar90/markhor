#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{ProbePlan, Script};
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use markhor_contract::usage_summary::ChatUsageReply;
use markhor_contract::warm::WarmChatsReply;
use support::accounts::{accounts, added, chat_on, say, start};

fn state(name: &str, state: McpConnection) -> McpServerState {
    McpServerState {
        name: name.to_owned(),
        state,
    }
}

async fn servers(
    client: &support::client::Client,
    chat: markhor_contract::ids::ConversationId,
) -> Vec<McpServerState> {
    let usage: ChatUsageReply = client
        .get(&format!("/v1/conversations/{chat}/usage"))
        .await
        .json();

    usage.mcp_servers
}

#[tokio::test]
async fn sign_in_uses_the_chats_account_and_thread_then_refreshes_and_retires() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let folder = account["folder"].as_str().unwrap().to_owned();

    accounts(&client, true).await;

    let chat = chat_on(&client, "claude", account["account_id"].as_str().unwrap()).await;
    let needs = vec![state("linear", McpConnection::NeedsAuth)];
    let connected = vec![state("linear", McpConnection::Connected)];

    world.claude.push_script(
        Script::new()
            .session()
            .mcp_server("linear", McpConnection::NeedsAuth)
            .completed(),
    );
    say(&client, chat, "one").await;
    world
        .claude
        .probes
        .push_login(ProbePlan::Answer(Ok("https://auth.example/a".to_owned())));

    let reply = client
        .post(
            &format!("/v1/conversations/{chat}/mcp/linear/authenticate"),
            &serde_json::json!({}),
        )
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let seen = world.claude.probes.take_login().unwrap();

    assert_eq!(seen.config_dir, Some(folder.into()));
    assert!(seen.thread.is_some(), "the chat's native thread is passed");
    assert_eq!(servers(&client, chat).await, needs);

    let parked: WarmChatsReply = client.get("/v1/settings/warm-chats").await.json();

    assert!(parked.warm.contains(&chat), "parked before sign-in ends");
    (seen.done.unwrap())(connected.clone());

    for _ in 0..100 {
        if servers(&client, chat).await == connected {
            break;
        }

        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    assert_eq!(servers(&client, chat).await, connected);

    let warm: WarmChatsReply = client.get("/v1/settings/warm-chats").await.json();

    assert!(!warm.warm.contains(&chat), "the parked process is retired");
    world.server.stop();
}
