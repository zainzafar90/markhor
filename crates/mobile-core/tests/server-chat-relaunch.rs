#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/server-flow-kit-module.rs"]
mod kit;

use std::sync::Arc;

use kit::{Calls, open, pair, rows_of, start, until};
use markhor_mobile::{ClientConfig, CoreError, MarkhorClient, RowBody};
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn drafts_outbox_and_unpair_across_a_relaunch() {
    let dir = tempfile::tempdir().unwrap();
    let (_server, owner) = start(dir.path()).await;
    let _first = owner.chat("a").await;
    let target = owner.chat("b").await;
    let cache = tempfile::tempdir().unwrap();
    let (client, vault) = pair(&owner, cache.path()).await;
    let chat = open(&client, &target).await;

    chat.set_draft("half a thought".into()).unwrap();
    client.suspend();

    /* a send saved before a kill goes again with the same command id */
    let command_id = markhor_contract::ids::CommandId::new_v7().to_string();
    let saved =
        serde_json::from_str::<serde_json::Value>(vault.0.lock().unwrap().as_deref().unwrap())
            .unwrap();
    let origin = saved["origin"].as_str().unwrap().to_owned();
    let pairing_id = saved["pairing_id"].as_str().unwrap().to_owned();
    let stored = json!([{ "origin": origin, "pairing_id": pairing_id, "format": 3, "conversation_id": target,
        "command": { "command_id": command_id, "kind": "queue_next", "text": "sent before the kill", "settings": { "model": null } } }]);

    std::fs::write(cache.path().join("outbox.json"), stored.to_string()).unwrap();
    drop(chat);
    drop(client);

    let config = ClientConfig {
        user_agent: "Markhor/test".into(),
        cache_dir: cache.path().to_str().unwrap().into(),
        allow_loopback_http: true,
    };
    let relaunched = MarkhorClient::new(config, vault.clone(), Arc::new(Calls::default())).unwrap();

    relaunched.resume();

    let chat = open(&relaunched, &target).await;

    assert_eq!(chat.draft(), "half a thought");
    until("the saved send to reach the server", || {
        rows_of(&chat).iter().any(|row| matches!(&row.body, RowBody::User { text, .. } if text == "sent before the kill")).then_some(())
    })
    .await;
    until("the outbox to empty", || {
        std::fs::read_to_string(cache.path().join("outbox.json"))
            .map(|text| text.trim() == "[]")
            .ok()
            .filter(|done| *done)
    })
    .await;

    /* a revoked pairing wipes drafts and fences the open handle */
    let devices = owner.get("/v1/devices").await;
    let phone = devices["devices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["name"] == "phone")
        .unwrap();

    owner
        .post(
            &format!(
                "/v1/devices/{}/revoke",
                phone["device_id"].as_str().unwrap()
            ),
            json!({}),
        )
        .await;
    assert!(matches!(
        relaunched.refresh().await,
        Err(CoreError::Unpaired)
    ));
    until("drafts to be wiped", || {
        (!cache.path().join("drafts.json").exists()).then_some(())
    })
    .await;
    assert_eq!(chat.draft(), "");
    assert!(matches!(
        chat.set_draft("late".into()),
        Err(CoreError::Unpaired)
    ));
}
