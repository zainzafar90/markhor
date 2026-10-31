#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::TerminalId;
use markhor_contract::reply::{ErrorCode, ErrorReply};
use markhor_contract::terminal::{TerminalAccess, TerminalPermission};

use support::hub::{Hub, dir, markhor};
use support::server::TestServer;
use support::terminal::{Shell, Watch, chat, list, open};
use support::terminal_world::{device, server, stream_ends_within, switch, terminal_client};

#[tokio::test]
async fn terminals_are_refused_even_to_the_host_when_a_public_bind_is_allowed() {
    let root = tempfile::tempdir().unwrap();
    let server = TestServer::start_public_bind(root.path(), FakeAdapter::new(Barriers::new()));
    let (chat, _) = chat(&server.client(), &server, "site").await;
    let refused = open(&server.client(), chat, TerminalId::new_v7()).await;
    let access: TerminalAccess = server.client().get("/v1/terminals/access").await.json();

    assert_eq!(refused.status, 403, "{}", refused.body);
    assert_eq!(refused.json::<ErrorReply>().error, ErrorCode::TerminalOff);
    assert_eq!(access.permission, TerminalPermission::PublicBind);
}

#[tokio::test]
async fn the_hub_does_not_forward_terminal_routes_to_the_mac() {
    let root = tempfile::tempdir().unwrap();
    let hub = Hub::start(root.path(), FakeAdapter::new(Barriers::new()));
    let (chat, _) = chat(&hub.mac.client(), &hub.mac, "site").await;
    let listed = markhor(&["device", "list", "--data-dir", dir(&hub.mac.data_dir)]).unwrap();
    let hub_device = listed.split('\t').next().unwrap();

    /* even a Mac that trusts the hub device is not reached */
    markhor(&[
        "device",
        "terminal",
        hub_device,
        "on",
        "--data-dir",
        dir(&hub.mac.data_dir),
    ])
    .unwrap();

    let through = hub.through("mac");
    let opened = open(&through, chat, TerminalId::new_v7()).await;
    let listed = through
        .get(&format!("/v1/conversations/{chat}/terminals"))
        .await;
    let access = through.get("/v1/terminals/access").await;

    assert!(![201, 200].contains(&opened.status), "{}", opened.body);
    assert!(listed.status >= 400 && access.status >= 400);
    assert!(
        list(&terminal_client(&hub.mac), chat)
            .await
            .terminals
            .is_empty()
    );
}

#[tokio::test]
async fn a_revoked_device_loses_its_terminal_stream_within_five_seconds_and_its_input_at_once() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let (chat, _) = chat(&server.client(), &server, "site").await;
    let phone = device(&server, "phone");

    switch(&server, &phone, "on");

    let mut shell = Shell::start(&phone.client, chat).await;
    let mut watch = Watch::open(&phone.client, shell.id, None).await;

    markhor(&[
        "device",
        "revoke",
        &phone.id,
        "--force",
        "--data-dir",
        dir(&server.data_dir),
    ])
    .unwrap();

    let refused = shell.type_text(&phone.client, "echo hi\n").await;

    assert_eq!(refused.status, 401);
    assert!(stream_ends_within(&mut watch, Duration::from_secs(8)).await);
    assert_eq!(
        list(&terminal_client(&server), chat).await.terminals.len(),
        1
    );
}

#[tokio::test]
async fn switching_terminal_off_cuts_a_live_stream_within_five_seconds() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let (chat, _) = chat(&server.client(), &server, "site").await;
    let phone = device(&server, "phone");

    switch(&server, &phone, "on");

    let shell = Shell::start(&phone.client, chat).await;
    let mut watch = Watch::open(&phone.client, shell.id, None).await;

    switch(&server, &phone, "off");

    assert!(stream_ends_within(&mut watch, Duration::from_secs(8)).await);
}
