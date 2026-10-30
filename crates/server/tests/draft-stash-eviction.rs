#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::draft_stash::{StashList, StashSaved};
use markhor_contract::ids::StashId;
use serde_json::json;

use support::client::Client;
use support::server::TestServer;

async fn fill(client: &Client) -> StashList {
    for at in 0..20 {
        assert_eq!(
            client
                .post(
                    "/v1/stash",
                    &json!({ "stash_id": StashId::new_v7(), "text": format!("draft {at}") })
                )
                .await
                .status,
            200
        );
    }

    client.get("/v1/stash").await.json()
}

#[tokio::test]
async fn stale_eviction_approval_cannot_drop_a_different_devices_draft() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let before = fill(&client).await;
    let oldest = before.entries.last().unwrap().stash_id;
    let path = format!("/v1/stash?expected_drop={oldest}");
    let first = json!({ "stash_id": StashId::new_v7(), "text": "device B" });

    let saved: StashSaved = client.post(&path, &first).await.json();

    assert_eq!(saved.dropped.unwrap().stash_id, oldest);

    let after: StashList = client.get("/v1/stash").await.json();
    let stale = json!({ "stash_id": StashId::new_v7(), "text": "device A" });
    let refused = client.post(&path, &stale).await;

    assert_eq!(
        refused.status, 409,
        "device A approved only the original victim"
    );
    assert_eq!(client.get("/v1/stash").await.json::<StashList>(), after);

    let victim = after.entries.last().unwrap().stash_id;
    let approved = format!("/v1/stash?expected_drop={victim}");
    let confirmed: StashSaved = client.post(&approved, &stale).await.json();

    assert_eq!(confirmed.dropped.unwrap().stash_id, victim);
    assert_eq!(client.post(&approved, &stale).await.status, 200);
    assert_eq!(
        client
            .get("/v1/stash")
            .await
            .json::<StashList>()
            .entries
            .len(),
        20
    );
}

#[tokio::test]
async fn an_unknown_stash_list_cannot_authorize_eviction() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let before = fill(&client).await;
    let reply = client
        .post(
            "/v1/stash",
            &json!({ "stash_id": StashId::new_v7(), "text": "not approved" }),
        )
        .await;

    assert_eq!(reply.status, 409);
    assert_eq!(client.get("/v1/stash").await.json::<StashList>(), before);
}

#[tokio::test]
async fn simultaneous_saves_cannot_share_an_eviction_approval() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let before = fill(&client).await;
    let oldest = before.entries.last().unwrap().stash_id;
    let path = format!("/v1/stash?expected_drop={oldest}");
    let phone = json!({ "stash_id": StashId::new_v7(), "text": "phone" });
    let laptop = json!({ "stash_id": StashId::new_v7(), "text": "laptop" });
    let (first, second) = tokio::join!(client.post(&path, &phone), client.post(&path, &laptop));
    let mut statuses = [first.status, second.status];

    statuses.sort();
    assert_eq!(statuses, [200, 409]);

    let after: StashList = client.get("/v1/stash").await.json();

    assert_eq!(after.entries.len(), 20);
    assert_eq!(
        after.entries.last().unwrap().stash_id,
        before.entries[18].stash_id
    );
}
