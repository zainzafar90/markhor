#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::draft_stash::{StashList, StashSaved, StashTaken};
use markhor_contract::ids::StashId;
use serde_json::{Value, json};
use uuid::Uuid;

use support::client::Client;
use support::server::TestServer;
use support::workspace::error_code;

fn save(text: &str) -> Value {
    json!({ "stash_id": StashId::new_v7(), "text": text })
}

async fn list(client: &Client) -> StashList {
    client.get("/v1/stash").await.json()
}

#[tokio::test]
async fn a_stashed_draft_survives_a_restart_and_is_taken_once_across_devices() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let body = save("Refactor the parser");
    let saved: StashSaved = server.client().post("/v1/stash", &body).await.json();
    let retried = server.client().post("/v1/stash", &body).await;

    assert_eq!(retried.status, 200);
    assert_eq!(list(&server.client()).await.entries.len(), 1);
    server.stop();

    let server = TestServer::start(dir.path(), adapter);
    let phone = server.client();
    let laptop = server.client();
    let listed = list(&laptop).await;
    let path = format!("/v1/stash/{}/take", saved.entry.stash_id);

    assert_eq!(listed.limit, 20);
    assert_eq!(listed.entries[0].preview, "Refactor the parser");

    let taken: StashTaken = phone
        .post(&path, &json!({ "request_id": Uuid::now_v7() }))
        .await
        .json();
    let late = laptop
        .post(&path, &json!({ "request_id": Uuid::now_v7() }))
        .await;

    assert_eq!(taken.text, "Refactor the parser");
    assert_eq!(
        (late.status, error_code(&late).as_str()),
        (404, "not_found")
    );
    assert!(list(&laptop).await.entries.is_empty());
}

#[tokio::test]
async fn the_twenty_first_draft_pushes_out_the_oldest_and_the_reply_names_it() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();

    for at in 0..20 {
        let saved: StashSaved = client
            .post("/v1/stash", &save(&format!("d{at}")))
            .await
            .json();

        assert_eq!(saved.dropped, None);
    }

    let oldest = list(&client).await.entries.last().unwrap().stash_id;
    let path = format!("/v1/stash?expected_drop={oldest}");
    let saved: StashSaved = client.post(&path, &save("d20")).await.json();
    let listed = list(&client).await;

    assert_eq!(saved.dropped.map(|old| old.preview).as_deref(), Some("d0"));
    assert_eq!(listed.entries.len(), 20);
    assert_eq!(listed.entries[0].preview, "d20");
}

#[tokio::test]
async fn empty_huge_or_malformed_drafts_are_refused_and_remove_reports_gone_entries() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let huge = "a".repeat(1024 * 1024 + 1);

    for body in [
        save("   "),
        save(&huge),
        json!({ "text": "no id" }),
        json!({ "stash_id": "x", "text": "bad id" }),
    ] {
        let reply = client.post("/v1/stash", &body).await;

        assert!(
            reply.status == 400 || reply.status == 413,
            "{}",
            reply.status
        );
    }

    let gone = client
        .post(
            &format!("/v1/stash/{}/remove", StashId::new_v7()),
            &json!({}),
        )
        .await;

    assert_eq!(gone.status, 404);
    assert!(list(&client).await.entries.is_empty());
}
