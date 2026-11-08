#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::preview::{GatewayState, PreviewServers, PreviewSlotReply, PreviewTicket};
use markhor_contract::reply::{ErrorCode, ErrorReply};
use serde_json::json;

use support::client::Client;
use support::preview_world::{Dev, open, ticket, wait_listed};
use support::server::TestServer;
use support::terminal::chat;
use support::terminal_world::server;

#[tokio::test]
async fn under_a_public_bind_the_gateway_is_off_and_every_preview_route_says_so() {
    let root = tempfile::tempdir().unwrap();
    let server = TestServer::start_public_bind(root.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, _) = chat(&client, &server, "site").await;
    let dev = Dev::start(root.path(), Some(&chat.to_string()));
    let listed = client
        .get(&format!("/v1/conversations/{chat}/preview/servers"))
        .await;
    let opened = open(&client, chat, dev.port, true).await;
    let ticketed = ticket(&client, chat, 0).await;

    assert_eq!(
        listed.json::<PreviewServers>().gateway,
        GatewayState::PublicBind
    );
    assert!(listed.json::<PreviewServers>().servers.is_empty());
    assert_eq!(opened.status, 403, "{}", opened.body);
    assert_eq!(opened.json::<ErrorReply>().error, ErrorCode::PreviewOff);
    assert_eq!(ticketed.status, 403, "{}", ticketed.body);
}

#[tokio::test]
async fn a_request_without_a_bearer_reaches_no_preview_route() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let (chat, _) = chat(&server.client(), &server, "site").await;
    let bare = Client {
        token: None,
        ..server.client()
    };
    let base = format!("/v1/conversations/{chat}/preview");

    for path in [format!("{base}/servers"), format!("{base}/slots")] {
        assert_eq!(bare.get(&path).await.status, 401, "{path}");
    }

    for path in [
        format!("{base}/slots"),
        format!("{base}/slots/0/ticket"),
        format!("{base}/slots/0/close"),
    ] {
        let reply = bare
            .post(&path, &json!({ "port": 5173, "confirmed": true }))
            .await;

        assert_eq!(reply.status, 401, "{path}");
    }
}

#[tokio::test]
async fn closing_a_slot_stops_its_listener_so_an_unused_ticket_has_nowhere_to_go() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = server.client();
    let (chat, _) = chat(&client, &server, "site").await;
    let dev = Dev::start(root.path(), Some(&chat.to_string()));

    wait_listed(&client, chat, dev.port).await;

    let opened: PreviewSlotReply = open(&client, chat, dev.port, false).await.json();
    let slot = opened.slot.slot;
    let issued: PreviewTicket = ticket(&client, chat, slot).await.json();
    let closed = client
        .post(
            &format!("/v1/conversations/{chat}/preview/slots/{slot}/close"),
            &json!({}),
        )
        .await;

    assert_eq!(closed.status, 200);
    assert!(
        stops_listening(issued.gateway_port).await,
        "the closed slot's port must stop listening"
    );
}

/* a free-port connect can self-connect */
async fn stops_listening(port: u16) -> bool {
    for _ in 0..40 {
        if tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .is_err()
        {
            return true;
        }

        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    false
}
