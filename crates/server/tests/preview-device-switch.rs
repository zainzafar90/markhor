#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::preview_world::{Dev, get_with_cookie, open, servers, sign_in, wait_listed};
use support::terminal::chat;
use support::terminal_world::{device, preview_switch, server};

#[tokio::test]
async fn a_new_device_cannot_preview_until_the_switch_is_on() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let (chat, _) = chat(&server.client(), &server, "site").await;
    let phone = device(&server, "phone");
    let listed = phone
        .client
        .get(&format!("/v1/conversations/{chat}/preview/servers"))
        .await;
    let opened = open(&phone.client, chat, 4000, false).await;

    assert_eq!(listed.status, 403, "{}", listed.body);
    assert!(listed.body.contains("preview_off"), "{}", listed.body);
    assert_eq!(opened.status, 403, "{}", opened.body);

    preview_switch(&server, &phone, "on");

    assert!(servers(&phone.client, chat).await.servers.is_empty());
}

#[tokio::test]
async fn switching_preview_off_cuts_the_devices_cookie_at_once() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let (chat, _) = chat(&server.client(), &server, "site").await;
    let phone = device(&server, "phone");
    let dev = Dev::start(root.path(), Some(&chat.to_string()));

    preview_switch(&server, &phone, "on");
    wait_listed(&phone.client, chat, dev.port).await;

    let (slot, cookie) = sign_in(&phone.client, chat, dev.port).await;
    let port = slot.slot.gateway_port;
    let before = get_with_cookie(port, "/", &cookie).await;
    let switched = server
        .client()
        .post(
            &format!("/v1/devices/{}/preview", phone.id),
            &json!({ "enabled": false }),
        )
        .await;
    let after = get_with_cookie(port, "/", &cookie).await;

    assert_eq!(before.status, 200);
    assert_eq!(switched.status, 200, "{}", switched.body);
    assert_eq!(after.status, 401);
}
