#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::device::{DeviceKind, PairingLink};
use markhor_contract::reply::ErrorCode;
use serde_json::{Value, json};

use support::devices::{as_device, claim, devices, error_of, guest_device, owner_device, start};

const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0)";

#[tokio::test]
async fn an_owner_renames_switches_and_revokes_and_no_token_is_ever_returned() {
    let (_root, server) = start();
    let owner = owner_device(&server, "mac").await;
    let client = as_device(&server, &owner.token);
    let guest = guest_device(&server, &client, IPHONE).await;
    let path = |action: &str| format!("/v1/devices/{}/{action}", guest.device_id);

    for (action, body) in [
        ("rename", json!({ "name": "iphone-zain" })),
        ("terminal", json!({ "enabled": true })),
        ("hub", json!({ "enabled": true })),
    ] {
        let reply = client.post(&path(action), &body).await;

        assert_eq!(reply.status, 200, "{action}: {}", reply.body);
        assert!(!reply.body.contains(&owner.token) && !reply.body.contains(&guest.token));
        assert!(!reply.body.contains("sha256"));
    }

    let list = devices(&client).await;
    let row = list
        .devices
        .iter()
        .find(|row| row.device_id == guest.device_id)
        .unwrap();

    assert!(list.can_manage);
    assert_eq!(row.name, "iphone-zain");
    assert!(row.terminal && row.hub && !row.owner);
    assert_eq!(row.kind, Some(DeviceKind::Hub));

    let bad = client.post(&path("rename"), &json!({ "name": "  " })).await;

    assert_eq!(error_of(&bad), ErrorCode::Invalid);

    let gone = client.post(&path("revoke"), &json!({})).await;

    assert_eq!(gone.status, 200, "{}", gone.body);
    assert_eq!(devices(&client).await.devices.len(), 1);
    assert_eq!(
        as_device(&server, &guest.token)
            .get("/v1/devices")
            .await
            .status,
        401
    );
}

#[tokio::test]
async fn a_phone_pairing_browser_is_labelled_a_phone() {
    let (_root, server) = start();
    let owner = owner_device(&server, "mac").await;
    let client = as_device(&server, &owner.token);

    guest_device(&server, &client, IPHONE).await;

    let kinds: Vec<Option<DeviceKind>> = devices(&client)
        .await
        .devices
        .iter()
        .map(|row| row.kind)
        .collect();

    assert_eq!(kinds, vec![None, Some(DeviceKind::Phone)]);
}

#[tokio::test]
async fn pairing_links_are_limited_to_a_burst_of_five() {
    let (_root, server) = start();
    let owner = owner_device(&server, "mac").await;
    let client = as_device(&server, &owner.token);

    for _ in 0..5 {
        let reply = client
            .post("/v1/devices/pairing-links", &json!({ "name": "new" }))
            .await;

        assert_eq!(reply.status, 200, "{}", reply.body);
    }

    let sixth = client
        .post("/v1/devices/pairing-links", &json!({ "name": "new" }))
        .await;

    assert_eq!(sixth.status, 429);
    assert!(sixth.header("retry-after").is_some());
}

#[tokio::test]
async fn a_link_lasts_ten_minutes_works_once_and_the_reply_has_no_token() {
    let (_root, server) = start();
    let reply = server
        .client()
        .post("/v1/devices/pairing-links", &json!({ "name": "ipad" }))
        .await;
    let link: PairingLink = reply.json();

    assert_eq!(link.ttl_secs, 600);
    assert!(!reply.body.contains(&server.token));

    let first = claim(&server, &link.code, "").await;
    let again = server
        .anonymous()
        .post("/v1/pair", &json!({ "code": link.code }))
        .await;

    assert_eq!(again.status, 401);
    assert!(!first.token.is_empty());
}

#[tokio::test]
async fn a_request_stamps_when_the_device_was_last_seen() {
    let (_root, server) = start();
    let owner = owner_device(&server, "mac").await;
    let client = as_device(&server, &owner.token);

    client.get("/v1/environment").await;

    let list: Value = client.get("/v1/devices").await.value();

    assert!(list["devices"][0]["last_seen_unix"].as_u64().unwrap() > 1_700_000_000);
}
