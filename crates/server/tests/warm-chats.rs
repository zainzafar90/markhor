#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::Adapter;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use markhor_contract::warm::{WarmCap, WarmChatsReply};
use serde_json::json;

use support::client::Client;
use support::controls_flow::set_controls;
use support::flow::{create_conversation, send_new, wait_status};
use support::server::TestServer;

const WARM: &str = "/v1/settings/warm-chats";

fn start() -> (TestServer, Arc<FakeAdapter>) {
    let dir = tempfile::tempdir().unwrap().keep();
    let adapter = FakeAdapter::new(Barriers::new());

    (TestServer::start(&dir, adapter.clone()), adapter)
}

async fn turn(client: &Client, chat: ConversationId, text: &str) {
    let command = send_new(client, chat, text).await;

    wait_status(client, chat, command, CommandStatus::Completed).await;
}

async fn warm(client: &Client) -> WarmChatsReply {
    client.get(WARM).await.json()
}

#[tokio::test]
async fn by_default_a_finished_turn_parks_its_agent_and_the_next_message_reuses_it() {
    let (server, adapter) = start();
    let client = server.client();
    let chat = create_conversation(&client).await;
    let reply = warm(&client).await;

    assert!(reply.enabled);
    assert_eq!((reply.cap, reply.idle_minutes), (WarmCap::Two, 30));

    turn(&client, chat, "one").await;
    assert_eq!(warm(&client).await.warm, vec![chat]);
    turn(&client, chat, "two").await;

    assert_eq!(adapter.warm_starts(), vec![false, true]);
    assert!(adapter.starts().iter().all(|start| start.keep_warm));
    assert_eq!(warm(&client).await.warm, vec![chat]);
}

#[tokio::test]
async fn over_the_cap_the_least_recently_used_chat_loses_its_agent() {
    let (server, adapter) = start();
    let client = server.client();
    let mut chats = Vec::new();

    for text in ["first", "second", "third"] {
        let chat = create_conversation(&client).await;

        turn(&client, chat, text).await;
        chats.push(chat);
    }

    let mut kept = vec![chats[1], chats[2]];

    kept.sort();
    assert_eq!(warm(&client).await.warm, kept);

    turn(&client, chats[0], "back again").await;

    assert_eq!(
        adapter.warm_starts().last(),
        Some(&false),
        "evicted, so cold"
    );
}

#[tokio::test]
async fn a_chat_settings_change_ends_the_warm_agent_so_the_next_turn_starts_fresh() {
    let (server, adapter) = start();
    let client = server.client();
    let chat = create_conversation(&client).await;
    let changes = [
        json!({ "effort": "high" }),
        json!({ "permission_mode": "full_access" }),
        json!({ "plan": "on" }),
        json!({ "default_model": "fake-other" }),
    ];

    turn(&client, chat, "start").await;

    for change in changes {
        assert_eq!(set_controls(&client, chat, change.clone()).await, 200);
        turn(&client, chat, "after a change").await;
        assert_eq!(adapter.warm_starts().last(), Some(&false), "{change}");
    }

    turn(&client, chat, "unchanged").await;
    assert_eq!(adapter.warm_starts().last(), Some(&true));
}

#[tokio::test]
async fn turning_warm_chats_off_ends_every_parked_agent_and_stops_parking() {
    let (server, adapter) = start();
    let client = server.client();
    let chat = create_conversation(&client).await;

    turn(&client, chat, "warm it").await;

    let off = client
        .post(WARM, &json!({ "enabled": false, "cap": "five" }))
        .await;
    let reply: WarmChatsReply = off.json();

    assert_eq!((reply.enabled, reply.cap), (false, WarmCap::Five));
    assert!(reply.warm.is_empty());
    assert!(adapter.warm_chats().is_empty());

    turn(&client, chat, "cold now").await;

    assert_eq!(adapter.warm_starts().last(), Some(&false));
    assert_eq!(
        adapter.starts().last().map(|start| start.keep_warm),
        Some(false)
    );
    assert!(warm(&client).await.warm.is_empty());
}

#[tokio::test]
async fn an_unknown_cap_is_rejected_and_the_setting_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let bad = json!({ "enabled": true, "cap": "three" });
    let good = json!({ "enabled": true, "cap": "unlimited" });

    assert_eq!(client.post(WARM, &bad).await.status, 400);
    assert_eq!(client.post(WARM, &good).await.status, 200);
    server.stop();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    assert_eq!(warm(&server.client()).await.cap, WarmCap::Unlimited);
}

#[tokio::test]
async fn archiving_a_chat_ends_its_warm_agent() {
    let (server, adapter) = start();
    let client = server.client();
    let chat = create_conversation(&client).await;

    turn(&client, chat, "warm it").await;

    let path = format!("/v1/conversations/{chat}/archive");

    assert_eq!(client.post(&path, &json!({})).await.status, 200);
    assert!(warm(&client).await.warm.is_empty());
    assert!(adapter.warm_chats().is_empty());
}

#[tokio::test]
async fn a_chat_settings_change_is_refused_while_the_parked_agent_has_background_work() {
    let (server, adapter) = start();
    let client = server.client();
    let chat = create_conversation(&client).await;
    let change = json!({ "subagents": "off" });

    turn(&client, chat, "start").await;
    adapter.mark_warm_busy(chat, true);

    let refused = client
        .post(&format!("/v1/conversations/{chat}/settings"), &change)
        .await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(adapter.warm_chats(), vec![chat]);

    adapter.mark_warm_busy(chat, false);

    assert_eq!(set_controls(&client, chat, change).await, 200);
}
