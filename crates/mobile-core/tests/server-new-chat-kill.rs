#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/server-flow-kit-module.rs"]
mod kit;

use std::sync::Arc;

use kit::{Calls, MemoryVault, Owner, assistant_texts, open, pair, rows_of, start_with, until};
use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_mobile::{ClientConfig, MarkhorClient, RowBody};
use serde_json::json;

/* the intent a killed process left on disk: ids chosen, create owed */
fn write_intent(cache: &std::path::Path, vault: &MemoryVault, chat: &str, command: &str) {
    let saved =
        serde_json::from_str::<serde_json::Value>(vault.0.lock().unwrap().as_deref().unwrap())
            .unwrap();
    let stored = json!([{
        "origin": saved["origin"], "pairing_id": saved["pairing_id"], "format": 3,
        "conversation_id": chat,
        "create": { "conversation_id": chat, "harness": "fake", "project_id": null },
        "command": { "command_id": command, "kind": "queue_next",
                     "text": "first words", "settings": { "model": null } }
    }]);

    std::fs::write(cache.join("outbox.json"), stored.to_string()).unwrap();
}

async fn killed_and_relaunched(owner: &Owner, cache: &std::path::Path, created_before_kill: bool) {
    let (client, vault) = pair(owner, cache).await;
    let (chat, command) = (kit::uuid_text(), kit::uuid_text());

    until("the agents", || {
        Some(()).filter(|()| !client.agents().is_empty())
    })
    .await;

    if created_before_kill {
        owner
            .post(
                "/v1/conversations",
                json!({ "conversation_id": chat, "harness": "fake" }),
            )
            .await;
    }

    client.suspend();
    write_intent(cache, &vault, &chat, &command);
    drop(client);

    let config = ClientConfig {
        user_agent: "Markhor/test".into(),
        cache_dir: cache.to_str().unwrap().into(),
        allow_loopback_http: true,
    };
    let relaunched = MarkhorClient::new(config, vault, Arc::new(Calls::default())).unwrap();

    relaunched.resume();

    until("the outbox to empty", || {
        std::fs::read_to_string(cache.join("outbox.json"))
            .is_ok_and(|text| text.trim() == "[]")
            .then_some(())
    })
    .await;

    let opened = open(&relaunched, &chat).await;

    until("the reply", || {
        assistant_texts(&opened)
            .iter()
            .any(|text| text.contains("after the kill"))
            .then_some(())
    })
    .await;
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    let sent = rows_of(&opened)
        .iter()
        .filter(|row| matches!(&row.body, RowBody::User { text, .. } if text == "first words"))
        .count();

    assert_eq!(sent, 1, "the first message shows once");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_kill_before_the_create_still_makes_the_chat_and_sends_once() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().text("after the kill").completed());
    adapter.push_script(Script::new().session().text("never used").completed());

    let (_server, owner) = start_with(dir.path(), adapter.clone()).await;
    let cache = tempfile::tempdir().unwrap();

    killed_and_relaunched(&owner, cache.path(), false).await;

    assert_eq!(adapter.starts().len(), 1, "the agent ran it once");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_kill_after_the_create_reached_the_server_replays_it_and_sends_once() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().text("after the kill").completed());
    adapter.push_script(Script::new().session().text("never used").completed());

    let (_server, owner) = start_with(dir.path(), adapter.clone()).await;
    let cache = tempfile::tempdir().unwrap();

    killed_and_relaunched(&owner, cache.path(), true).await;

    assert_eq!(adapter.starts().len(), 1, "the agent ran it once");
}
