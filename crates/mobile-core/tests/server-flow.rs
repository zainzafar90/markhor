#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/server-flow-kit-module.rs"]
mod kit;

use std::sync::Arc;

use kit::{Calls, MemoryVault, start, status_of, until};
use markhor_mobile::{CardStatus, ClientConfig, ConnectionState, CoreError, MarkhorClient};
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pair_list_stream_resume_approve_and_get_unpaired() {
    let dir = tempfile::tempdir().unwrap();
    let (_server, owner) = start(dir.path()).await;
    let waiting = owner.chat("needs a tool").await;
    let link = owner
        .post("/v1/devices/pairing-links", json!({ "name": "phone" }))
        .await;
    let pair_link = format!("{}/#pair={}", owner.base, link["code"].as_str().unwrap());
    let vault = Arc::new(MemoryVault::default());
    let calls = Arc::new(Calls::default());
    let cache = tempfile::tempdir().unwrap();
    let config = ClientConfig {
        user_agent: "Markhor/test (Android; Mobile)".into(),
        cache_dir: cache.path().to_str().unwrap().into(),
        allow_loopback_http: true,
    };
    let client = MarkhorClient::new(config, vault.clone(), calls.clone()).unwrap();

    let preview = client.pair_preview(pair_link.clone()).unwrap();

    assert!(preview.carries_credential && preview.host.starts_with("127.0.0.1:"));
    client.pair_claim(pair_link.clone()).await.unwrap();
    assert!(
        vault
            .0
            .lock()
            .unwrap()
            .as_deref()
            .unwrap()
            .contains("\"token\"")
    );
    assert!(
        client.pair_claim(pair_link).await.is_err(),
        "a code works once"
    );

    until("a live inbox with the waiting chat", || {
        (client.connection_state() == ConnectionState::Connected
            && status_of(&client, &waiting) == Some(CardStatus::NeedsYou))
        .then_some(())
    })
    .await;
    assert!(*calls.0.lock().unwrap() > 0);

    client.suspend();
    assert_eq!(client.connection_state(), ConnectionState::Suspended);

    let second = owner.chat("say hello").await;

    client.resume();
    until("the chat started while suspended", || {
        (status_of(&client, &second) == Some(CardStatus::Done)).then_some(())
    })
    .await;
    assert_eq!(client.connection_state(), ConnectionState::Connected);

    let detail = client.approval_detail(waiting.clone(), None).await.unwrap();

    assert_eq!(detail.summary, "touch markhor-approval-test");
    assert!(detail.can_allow);
    client
        .decide_approval(detail.approval_id.clone(), true, None)
        .await
        .unwrap();
    until("the approved run to finish", || {
        (status_of(&client, &waiting) == Some(CardStatus::Done)).then_some(())
    })
    .await;
    assert!(matches!(
        client.decide_approval(detail.approval_id, true, None).await,
        Err(CoreError::Invalid { .. } | CoreError::NotPending)
    ));

    let devices = owner.get("/v1/devices").await;
    let phone = devices["devices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|device| device["name"] == "phone")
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

    assert!(matches!(client.refresh().await, Err(CoreError::Unpaired)));
    assert_eq!(client.connection_state(), ConnectionState::Unpaired);
    assert!(client.inbox_snapshot().cards.is_empty());
    until("the vault and cache to be wiped", || {
        (vault.0.lock().unwrap().is_none() && !cache.path().join("inbox-cache.json").exists())
            .then_some(())
    })
    .await;
}
