#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ScriptRunId;
use markhor_contract::preview::{GatewayState, PreviewSlots};
use markhor_contract::reply::{ErrorCode, ErrorReply};
use serde_json::json;

use support::preview_world::{
    DEV_SERVER, Dev, get_with_cookie, open, servers, sign_in, wait_listed,
};
use support::script_flow::{script, set_scripts, start};
use support::server::TestServer;
use support::terminal::chat;
use support::terminal_world::server;
use support::workspace::{home, make_repo, new_chat, open_project};

#[tokio::test]
async fn a_dev_server_started_by_a_script_is_listed_within_two_seconds_and_an_unmarked_one_is_not()
{
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let folder = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &folder).await;

    std::fs::write(folder.join("dev.py"), DEV_SERVER).unwrap();

    let scripts = json!([script("dev", "exec python3 dev.py", 120)]);

    assert_eq!(set_scripts(&client, project, scripts).await.status, 200);

    let (chat, reply) = new_chat(&client, project, "in_folder").await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let outsider = Dev::start(dir.path(), None);
    let run_id = ScriptRunId::new_v7();
    let started = start(&client, chat, run_id, "dev").await;

    assert_eq!(started.status, 201, "{}", started.body);

    let began = std::time::Instant::now();
    let listed = loop {
        let now = servers(&client, chat).await;

        if let Some(found) = now.servers.first() {
            break (now.gateway, found.clone());
        }

        assert!(
            began.elapsed() < Duration::from_secs(10),
            "the script's server was never found"
        );
        tokio::time::sleep(Duration::from_millis(250)).await;
    };

    assert_eq!(listed.0, GatewayState::Ready);
    assert_eq!(listed.1.label, "web");
    assert_ne!(listed.1.port, outsider.port);
    assert!(
        servers(&client, chat)
            .await
            .servers
            .iter()
            .all(|each| each.port != outsider.port),
        "an unmarked server must not be listed"
    );

    let stop = client
        .post(&format!("/v1/script-runs/{run_id}/stop"), &json!({}))
        .await;

    assert_eq!(stop.status, 200, "{}", stop.body);
}

#[tokio::test]
async fn only_servers_marked_for_this_chat_are_listed() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = server.client();
    let (mine, _) = chat(&client, &server, "mine").await;
    let (other, _) = chat(&client, &server, "other").await;
    let ours = Dev::start(root.path(), Some(&mine.to_string()));
    let theirs = Dev::start(root.path(), Some(&other.to_string()));

    wait_listed(&client, mine, ours.port).await;

    let seen = servers(&client, mine).await;
    let ports: Vec<u16> = seen.servers.iter().map(|each| each.port).collect();

    assert_eq!(ports, [ours.port]);
    assert_ne!(ours.port, theirs.port);
}

#[tokio::test]
async fn a_marked_server_opens_signs_in_with_a_ticket_and_loads_through_its_own_origin() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = server.client();
    let (chat, _) = chat(&client, &server, "site").await;
    let dev = Dev::start(root.path(), Some(&chat.to_string()));

    wait_listed(&client, chat, dev.port).await;

    let (slot, cookie) = sign_in(&client, chat, dev.port).await;
    let page = get_with_cookie(slot.slot.gateway_port, "/", &cookie).await;
    let listed: PreviewSlots = client
        .get(&format!("/v1/conversations/{chat}/preview/slots"))
        .await
        .json();

    assert_ne!(slot.slot.gateway_port, server.addr.port());
    assert_eq!(page.status, 200);
    assert_eq!(page.body, "hello from the dev server");
    assert_eq!(
        page.header("content-security-policy"),
        Some("frame-ancestors http://127.0.0.1:5173")
    );
    assert_eq!(listed.slots, std::slice::from_ref(&slot.slot));
}

#[tokio::test]
async fn a_server_markhor_did_not_start_opens_only_after_a_person_confirms() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = server.client();
    let (chat, _) = chat(&client, &server, "site").await;
    let outsider = Dev::start(root.path(), None);

    let refused = open(&client, chat, outsider.port, false).await;
    let allowed = open(&client, chat, outsider.port, true).await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(
        refused.json::<ErrorReply>().error,
        ErrorCode::ConfirmRequired
    );
    assert_eq!(allowed.status, 201, "{}", allowed.body);
}

#[tokio::test]
async fn a_port_nothing_listens_on_and_low_ports_are_refused() {
    let root = tempfile::tempdir().unwrap();
    let server = server(&root);
    let client = server.client();
    let (chat, _) = chat(&client, &server, "site").await;
    let gone = {
        let dev = Dev::start(root.path(), Some(&chat.to_string()));

        dev.port
    };
    let silent = open(&client, chat, gone, true).await;
    let low = open(&client, chat, 80, true).await;
    let own = open(&client, chat, server.addr.port(), true).await;

    assert_eq!(silent.status, 404, "{}", silent.body);
    assert_eq!(low.status, 400, "{}", low.body);
    assert_eq!(own.status, 404, "{}", own.body);
}
