#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::preview::{PreviewLocation, PreviewSlotReply, PreviewTicket};
use markhor_contract::reply::{ErrorCode, ErrorReply};
use serde_json::json;

use support::preview_world::{Dev, gateway, open, sign_in, ticket, wait_listed};
use support::terminal::chat;
use support::terminal_world::server;

#[tokio::test]
async fn a_closed_slot_stops_answering_and_the_pane_can_open_it_again() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = server.client();
    let (chat, _) = chat(&client, &server, "site").await;
    let dev = Dev::start(root.path(), Some(&chat.to_string()));

    wait_listed(&client, chat, dev.port).await;

    let (slot, _cookie) = sign_in(&client, chat, dev.port).await;
    let closed = client
        .post(
            &format!(
                "/v1/conversations/{chat}/preview/slots/{}/close",
                slot.slot.slot
            ),
            &json!({}),
        )
        .await;
    let again = open(&client, chat, dev.port, false).await;

    assert_eq!(closed.status, 200, "{}", closed.body);
    assert!(
        tokio::net::TcpStream::connect(("127.0.0.1", slot.slot.gateway_port))
            .await
            .is_err()
    );
    assert_eq!(again.status, 201, "{}", again.body);
    assert_ne!(
        again.json::<PreviewSlotReply>().slot.gateway_port,
        slot.slot.gateway_port
    );
}

#[tokio::test]
async fn a_ticket_for_a_slot_the_chat_does_not_have_is_not_found() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = server.client();
    let (chat, _) = chat(&client, &server, "site").await;
    let missing = ticket(&client, chat, 3).await;

    assert_eq!(missing.status, 404, "{}", missing.body);
    assert_eq!(missing.json::<ErrorReply>().error, ErrorCode::NotFound);
}

#[tokio::test]
async fn a_ticket_names_the_gateway_port_and_a_path_that_stays_on_the_slot() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = server.client();
    let (chat, _) = chat(&client, &server, "site").await;
    let dev = Dev::start(root.path(), Some(&chat.to_string()));

    wait_listed(&client, chat, dev.port).await;

    let opened: PreviewSlotReply = open(&client, chat, dev.port, false).await.json();
    let slot = opened.slot.slot;
    let path = format!("/v1/conversations/{chat}/preview/slots/{slot}/ticket");
    let good: PreviewTicket = client
        .post(&path, &json!({ "path": "/app?x=1" }))
        .await
        .json();

    assert_eq!(good.gateway_port, opened.slot.gateway_port);
    assert!(good.enter_path.starts_with("/__markhor/enter?ticket="));
    assert_eq!(good.expires_in_secs, 60);

    for bad in ["//evil.example", "http://evil.example/", "/a b", "app"] {
        let refused = client.post(&path, &json!({ "path": bad })).await;

        assert_eq!(refused.status, 400, "{bad}: {}", refused.body);
    }
}

#[tokio::test]
async fn the_app_reads_the_page_the_frame_last_loaded_and_only_for_its_own_slot() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = server.client();
    let (chat, _) = chat(&client, &server, "site").await;
    let dev = Dev::start(root.path(), Some(&chat.to_string()));

    wait_listed(&client, chat, dev.port).await;

    let (slot, cookie) = sign_in(&client, chat, dev.port).await;
    let path = format!(
        "/v1/conversations/{chat}/preview/slots/{}/location",
        slot.slot.slot
    );

    assert_eq!(client.get(&path).await.json::<PreviewLocation>().path, None);

    gateway(slot.slot.gateway_port)
        .send(
            "GET",
            "/docs?page=2",
            &[
                ("Cookie", &cookie),
                ("Sec-Fetch-Dest", "iframe"),
                ("Sec-Fetch-Mode", "navigate"),
            ],
            None,
        )
        .await;

    let seen: PreviewLocation = client.get(&path).await.json();

    assert_eq!(seen.path.as_deref(), Some("/docs?page=2"));
    assert_eq!(seen.slot, slot.slot.slot);

    let missing = client
        .get(&format!(
            "/v1/conversations/{chat}/preview/slots/3/location"
        ))
        .await;

    assert_eq!(missing.status, 404, "{}", missing.body);
}
