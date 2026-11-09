#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::TerminalId;
use markhor_contract::reply::{ErrorCode, ErrorReply};
use markhor_contract::terminal::{TerminalAccess, TerminalPermission, TerminalSettings};
use serde_json::json;

use support::terminal::{Shell, chat, open};
use support::terminal_world::{device, server, switch, terminal_client};

#[tokio::test]
async fn a_new_device_is_refused_a_terminal_until_the_host_turns_it_on() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let (chat, _) = chat(&server.client(), &server, "site").await;
    let phone = device(&server, "phone");
    let refused = open(&phone.client, chat, TerminalId::new_v7()).await;
    let listing = phone
        .client
        .get(&format!("/v1/conversations/{chat}/terminals"))
        .await;

    assert_eq!(refused.status, 403, "{}", refused.body);
    assert_eq!(refused.json::<ErrorReply>().error, ErrorCode::TerminalOff);
    assert_eq!(listing.status, 403);

    switch(&server, &phone, "on");

    assert_eq!(
        open(&phone.client, chat, TerminalId::new_v7()).await.status,
        201
    );
}

#[tokio::test]
async fn turning_the_switch_off_refuses_the_next_input_at_once() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let (chat, _) = chat(&server.client(), &server, "site").await;
    let phone = device(&server, "phone");

    switch(&server, &phone, "on");

    let mut shell = Shell::start(&phone.client, chat).await;

    assert_eq!(
        shell.type_text(&phone.client, "echo hi\n").await.status,
        200
    );

    switch(&server, &phone, "off");

    let refused = shell.type_text(&phone.client, "echo again\n").await;

    assert_eq!(refused.status, 403, "{}", refused.body);
}

#[tokio::test]
async fn a_device_with_access_may_switch_another_on_but_one_without_may_not() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let phone = device(&server, "phone");
    let tablet = device(&server, "tablet");

    switch(&server, &phone, "on");

    let body = json!({ "enabled": true });
    let denied = tablet
        .client
        .post(&format!("/v1/terminals/devices/{}", phone.id), &body)
        .await;
    let allowed = phone
        .client
        .post(&format!("/v1/terminals/devices/{}", tablet.id), &body)
        .await;
    let access: TerminalAccess = allowed.json();
    let mine = tablet.client.get("/v1/terminals/access").await;

    assert_eq!(denied.status, 403);
    assert_eq!(access.permission, TerminalPermission::Allowed);
    assert!(
        access
            .devices
            .iter()
            .any(|d| d.device_id == tablet.id && d.enabled)
    );
    assert_eq!(
        mine.json::<TerminalAccess>().permission,
        TerminalPermission::Allowed
    );
}

#[tokio::test]
async fn a_device_without_access_is_told_so_and_shown_no_device_list() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let tablet = device(&server, "tablet");
    let access: TerminalAccess = tablet.client.get("/v1/terminals/access").await.json();

    assert_eq!(access.permission, TerminalPermission::DeviceOff);
    assert!(access.devices.is_empty());
}

#[tokio::test]
async fn the_host_token_is_refused_a_terminal_over_http_like_a_device_with_its_switch_off() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let host = server.client();
    let (chat, _) = chat(&host, &server, "site").await;
    let refused = open(&host, chat, TerminalId::new_v7()).await;
    let listing = host
        .get(&format!("/v1/conversations/{chat}/terminals"))
        .await;
    let access: TerminalAccess = host.get("/v1/terminals/access").await.json();
    let switched = host
        .post("/v1/terminals/devices/anyone", &json!({ "enabled": true }))
        .await;

    assert_eq!(refused.status, 403, "{}", refused.body);
    assert_eq!(refused.json::<ErrorReply>().error, ErrorCode::TerminalOff);
    assert_eq!(listing.status, 403);
    assert_eq!(switched.status, 403);
    assert_eq!(access.permission, TerminalPermission::DeviceOff);
    assert!(access.devices.is_empty());
}

#[tokio::test]
async fn the_sign_in_terminal_sits_behind_the_same_switch_and_needs_a_known_agent() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let phone = device(&server, "phone");
    let body = json!({
        "terminal_id": TerminalId::new_v7(),
        "cols": 80,
        "rows": 24,
    });
    let refused = phone
        .client
        .post("/v1/terminals/sign-in/hermes", &body)
        .await;

    assert_eq!(refused.status, 403, "{}", refused.body);
    assert_eq!(refused.json::<ErrorReply>().error, ErrorCode::TerminalOff);

    switch(&server, &phone, "on");

    let unknown = phone
        .client
        .post("/v1/terminals/sign-in/hermes", &body)
        .await;

    assert_eq!(unknown.status, 404, "{}", unknown.body);
}

#[tokio::test]
async fn the_login_terminal_needs_the_switch_and_then_opens_with_no_chat() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let phone = device(&server, "phone");
    let body = json!({
        "terminal_id": TerminalId::new_v7(),
        "cols": 80,
        "rows": 24,
    });
    let refused = phone.client.post("/v1/terminals/login", &body).await;

    assert_eq!(refused.status, 403, "{}", refused.body);
    assert_eq!(refused.json::<ErrorReply>().error, ErrorCode::TerminalOff);

    switch(&server, &phone, "on");

    let opened = phone.client.post("/v1/terminals/login", &body).await;

    assert_eq!(opened.status, 201, "{}", opened.body);
    assert_eq!(
        opened.json::<serde_json::Value>()["terminal"]["conversation_id"],
        json!("00000000-0000-0000-0000-000000000000")
    );
}

#[tokio::test]
async fn the_idle_timeout_defaults_to_twelve_hours_and_a_change_is_kept() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let phone = terminal_client(&server);
    let first = phone.get("/v1/terminals/settings").await;

    assert_eq!(first.status, 200, "{}", first.body);
    assert_eq!(first.json::<TerminalSettings>().idle_hours, 12);

    let set = phone
        .post("/v1/terminals/settings", &json!({ "idle_hours": 48 }))
        .await;
    let again = phone.get("/v1/terminals/settings").await;
    let refused = phone
        .post("/v1/terminals/settings", &json!({ "idle_hours": 0 }))
        .await;

    assert_eq!(set.status, 200, "{}", set.body);
    assert_eq!(again.json::<TerminalSettings>().idle_hours, 48);
    assert_eq!(refused.status, 400, "{}", refused.body);
}
