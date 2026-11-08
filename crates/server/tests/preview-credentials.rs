#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};

use support::client::Client;
use support::hub::{dir, markhor};
use support::preview_world::{Dev, gateway, get_with_cookie, sign_in, wait_listed};
use support::server::TestServer;
use support::terminal::chat;
use support::terminal_world::{device, preview_switch, server};

#[tokio::test]
async fn a_preview_cookie_is_not_a_markhor_credential_and_the_api_ignores_it() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = server.client();
    let (chat, _) = chat(&client, &server, "site").await;
    let dev = Dev::start(root.path(), Some(&chat.to_string()));

    wait_listed(&client, chat, dev.port).await;

    let (slot, cookie) = sign_in(&client, chat, dev.port).await;

    let bare = Client {
        token: None,
        ..server.client()
    };

    let with_cookie = bare
        .send(
            "GET",
            "/v1/environment",
            &[("Cookie", cookie.as_str())],
            None,
        )
        .await;

    let on_gateway = gateway(slot.slot.gateway_port)
        .send(
            "GET",
            "/v1/environment",
            &[("Cookie", cookie.as_str())],
            None,
        )
        .await;

    assert_eq!(with_cookie.status, 401);
    assert_eq!(on_gateway.body, "hello from the dev server");
}

#[tokio::test]
async fn a_preview_origin_is_never_allowed_to_call_the_api_cross_origin() {
    let root = tempfile::tempdir().unwrap();

    let server = TestServer::start_with(
        root.path(),
        FakeAdapter::new(Barriers::new()),
        vec!["http://localhost:5173"],
        None,
    );

    let client = server.client();
    let (chat, _) = chat(&client, &server, "site").await;
    let dev = Dev::start(root.path(), Some(&chat.to_string()));

    wait_listed(&client, chat, dev.port).await;

    let (slot, _) = sign_in(&client, chat, dev.port).await;
    let origin = format!("http://127.0.0.1:{}", slot.slot.gateway_port);

    let preflight = client
        .send(
            "OPTIONS",
            "/v1/environment",
            &[
                ("Origin", origin.as_str()),
                ("Access-Control-Request-Method", "GET"),
                ("Access-Control-Request-Headers", "authorization"),
            ],
            None,
        )
        .await;

    let simple = client
        .send(
            "GET",
            "/v1/environment",
            &[("Origin", origin.as_str())],
            None,
        )
        .await;

    let ui = client
        .send(
            "GET",
            "/v1/environment",
            &[("Origin", "http://localhost:5173")],
            None,
        )
        .await;

    assert_eq!(preflight.header("access-control-allow-origin"), None);
    assert_eq!(simple.header("access-control-allow-origin"), None);

    assert_eq!(
        ui.header("access-control-allow-origin"),
        Some("http://localhost:5173")
    );
}

#[tokio::test]
async fn revoking_a_device_ends_its_preview_cookie_within_five_seconds() {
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

    markhor(&[
        "device",
        "revoke",
        &phone.id,
        "--force",
        "--data-dir",
        dir(&server.data_dir),
    ])
    .unwrap();

    let revoked_at = Instant::now();

    let after = loop {
        let reply = get_with_cookie(port, "/", &cookie).await;

        if reply.status == 401 || revoked_at.elapsed() > Duration::from_secs(8) {
            break reply;
        }

        tokio::time::sleep(Duration::from_millis(250)).await;
    };

    assert_eq!(before.status, 200);
    assert_eq!(after.status, 401);

    assert!(
        revoked_at.elapsed() <= Duration::from_secs(5),
        "{:?}",
        revoked_at.elapsed()
    );
}
