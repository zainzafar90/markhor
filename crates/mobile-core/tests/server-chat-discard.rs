#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/server-flow-kit-module.rs"]
mod kit;

use std::sync::Arc;

use kit::{Calls, pair, rows_of, start, until};
use markhor_mobile::{ClientConfig, MarkhorClient, RowBody, SendResolution, SendState};
use serde_json::json;

/* a phone that was killed with one unacknowledged send saved */
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn discarding_a_held_send_fences_its_id_on_the_real_server() {
    let dir = tempfile::tempdir().unwrap();
    let (_server, owner) = start(dir.path()).await;
    let target = owner.chat("a chat").await;
    let cache = tempfile::tempdir().unwrap();
    let (client, vault) = pair(&owner, cache.path()).await;

    client.suspend();

    let held = markhor_contract::ids::CommandId::new_v7().to_string();
    let saved =
        serde_json::from_str::<serde_json::Value>(vault.0.lock().unwrap().as_deref().unwrap())
            .unwrap();
    let record = json!([{ "origin": saved["origin"], "pairing_id": saved["pairing_id"],
        "format": 3, "phase": "held", "conversation_id": target,
        "command": { "command_id": held, "kind": "queue_next", "text": "never arrived",
                     "settings": { "model": null } } }]);

    std::fs::write(cache.path().join("outbox.json"), record.to_string()).unwrap();
    drop(client);

    let config = ClientConfig {
        user_agent: "Markhor/test".into(),
        cache_dir: cache.path().to_str().unwrap().into(),
        allow_loopback_http: true,
    };
    let relaunched = MarkhorClient::new(config, vault, Arc::new(Calls::default())).unwrap();

    relaunched.resume();
    until("the chat in the list", || {
        relaunched.open_chat(target.clone()).ok().map(|_| ())
    })
    .await;

    let chat = relaunched.open_chat(target.clone()).unwrap();
    let state_of = |chat: &markhor_mobile::ChatHandle| {
        rows_of(chat).iter().find_map(|row| match &row.body {
            RowBody::User {
                state, command_id, ..
            } if command_id.as_deref() == Some(held.as_str()) => Some(*state),
            _ => None,
        })
    };

    assert_eq!(state_of(&chat), Some(SendState::Unconfirmed));
    chat.resolve_send(held.clone(), SendResolution::Discard)
        .await
        .unwrap();
    assert_eq!(state_of(&chat), None, "the row is gone");
    until("the record to leave the outbox", || {
        std::fs::read_to_string(cache.path().join("outbox.json"))
            .map(|text| text.trim() == "[]")
            .ok()
            .filter(|done| *done)
    })
    .await;

    /* a late copy of the discarded send is refused and creates nothing */
    let late = owner
        .http
        .post(format!("{}/v1/conversations/{target}/commands", owner.base))
        .bearer_auth(&owner.token)
        .header("Content-Type", "application/json")
        .body(
            json!({ "command_id": held, "kind": "queue_next", "text": "never arrived",
                    "settings": { "model": null } })
            .to_string(),
        )
        .send()
        .await
        .unwrap();

    assert_eq!(late.status().as_u16(), 409);

    let blocks = owner
        .get(&format!("/v1/conversations/{target}/blocks"))
        .await
        .to_string();

    assert!(!blocks.contains("never arrived"));
}
