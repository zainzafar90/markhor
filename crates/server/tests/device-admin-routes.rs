#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::reply::ErrorCode;
use serde_json::json;

use support::devices::{as_device, devices, error_of, guest_device, owner_device, start};
use support::hub::{dir, markhor};

#[tokio::test]
async fn a_non_owner_reads_the_list_but_every_change_is_refused() {
    let (_root, server) = start();
    let owner = owner_device(&server, "mac").await;
    let guest = guest_device(&server, &as_device(&server, &owner.token), "").await;
    let guest_client = as_device(&server, &guest.token);
    let before = devices(&guest_client).await;
    let target = &owner.device_id;

    assert!(!before.can_manage);
    assert_eq!(before.devices.len(), 2);

    let refused = [
        ("rename", json!({ "name": "x" })),
        ("terminal", json!({ "enabled": true })),
        ("hub", json!({ "enabled": true })),
        ("revoke", json!({})),
    ];

    for (action, body) in refused {
        let reply = guest_client
            .post(&format!("/v1/devices/{target}/{action}"), &body)
            .await;

        assert_eq!(reply.status, 403, "{action}: {}", reply.body);
        assert_eq!(error_of(&reply), ErrorCode::OwnerOnly, "{action}");
    }

    let link = guest_client
        .post("/v1/devices/pairing-links", &json!({ "name": "again" }))
        .await;

    assert_eq!(error_of(&link), ErrorCode::OwnerOnly);
    assert_eq!(devices(&guest_client).await.devices, before.devices);
}

#[tokio::test]
async fn a_guest_with_the_shell_on_cannot_flip_another_devices_shell() {
    let (_root, server) = start();
    let owner = owner_device(&server, "mac").await;
    let owner_client = as_device(&server, &owner.token);
    let guest = guest_device(&server, &owner_client, "").await;
    let on = owner_client
        .post(
            &format!("/v1/devices/{}/terminal", guest.device_id),
            &json!({ "enabled": true }),
        )
        .await;

    assert_eq!(on.status, 200, "{}", on.body);

    let reply = as_device(&server, &guest.token)
        .post(
            &format!("/v1/terminals/devices/{}", owner.device_id),
            &json!({ "enabled": true }),
        )
        .await;

    assert_eq!(error_of(&reply), ErrorCode::OwnerOnly, "{}", reply.body);
}

#[tokio::test]
async fn revoking_the_device_you_are_using_needs_confirm_self() {
    let (_root, server) = start();
    let first = owner_device(&server, "mac").await;
    let second = owner_device(&server, "desktop").await;
    let client = as_device(&server, &first.token);
    let path = format!("/v1/devices/{}/revoke", first.device_id);
    let plain = client.post(&path, &json!({})).await;

    assert_eq!(error_of(&plain), ErrorCode::ConfirmRequired);
    assert_eq!(devices(&client).await.devices.len(), 2);

    let confirmed = client.post(&path, &json!({ "confirm_self": true })).await;

    assert_eq!(confirmed.status, 200, "{}", confirmed.body);
    assert_eq!(client.get("/v1/devices").await.status, 401);
    assert_eq!(
        as_device(&server, &second.token)
            .get("/v1/devices")
            .await
            .status,
        200
    );
}

#[tokio::test]
async fn the_last_owner_cannot_be_revoked_or_demoted_even_with_confirm_self() {
    let (_root, server) = start();
    let only = owner_device(&server, "mac").await;
    let client = as_device(&server, &only.token);

    guest_device(&server, &client, "").await;

    let revoke = client
        .post(
            &format!("/v1/devices/{}/revoke", only.device_id),
            &json!({ "confirm_self": true }),
        )
        .await;

    assert_eq!(revoke.status, 409);
    assert_eq!(error_of(&revoke), ErrorCode::LastOwner);
    assert_eq!(client.get("/v1/devices").await.status, 200);

    let demote = markhor(&[
        "device",
        "owner",
        &only.device_id,
        "off",
        "--data-dir",
        dir(&server.data_dir),
    ]);

    assert!(demote.unwrap_err().contains("last owner"));
}

#[tokio::test]
async fn an_owner_made_by_the_machine_can_promote_a_guest_and_then_step_down() {
    let (_root, server) = start();
    let only = owner_device(&server, "mac").await;
    let client = as_device(&server, &only.token);
    let guest = guest_device(&server, &client, "").await;
    let data = dir(&server.data_dir);

    markhor(&[
        "device",
        "owner",
        &guest.device_id,
        "on",
        "--data-dir",
        data,
    ])
    .unwrap();
    markhor(&[
        "device",
        "owner",
        &only.device_id,
        "off",
        "--data-dir",
        data,
    ])
    .unwrap();

    let promoted = as_device(&server, &guest.token);

    assert!(devices(&promoted).await.can_manage);
    assert!(!devices(&client).await.can_manage);
}
