#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use zenro_contract::ids::{ConversationId, TransferId};

use support::client::Client;
use support::flow::create_conversation;
use support::hub::{add_peer, dir, zenro};
use support::server::TestServer;
use support::transfer_moves::{local, peer, start_move, wait_move};
use support::transfer_world::move_world;

fn device_client(server: &TestServer, token: &str) -> Client {
    Client {
        token: Some(token.to_owned()),
        ..server.client()
    }
}

fn device_id(server: &TestServer, name: &str) -> String {
    let listed = zenro(&["device", "list", "--data-dir", dir(&server.data_dir)]).unwrap();

    listed
        .lines()
        .find(|line| line.split('\t').nth(1) == Some(name))
        .and_then(|line| line.split('\t').next())
        .unwrap()
        .to_owned()
}

fn mint(server: &TestServer, name: &str, extra: &[&str]) -> String {
    let mut args = vec!["device", "add", name];

    args.extend_from_slice(extra);
    args.extend_from_slice(&["--data-dir", dir(&server.data_dir)]);

    zenro(&args).unwrap()
}

async fn step_replies(client: &Client, chat: ConversationId) -> Vec<(String, u16, Value)> {
    let id = TransferId::new_v7();
    let finish = json!({ "outcome": "moved", "target_name": "mac" });
    let calls = [
        (
            format!("/v1/transfers/{id}/source/{chat}/lock"),
            json!({ "target_name": "mac" }),
        ),
        (
            format!("/v1/transfers/{id}/source/{chat}/unlock"),
            json!({}),
        ),
        (format!("/v1/transfers/{id}/source/{chat}/finish"), finish),
        (format!("/v1/transfers/{id}/target/abort"), json!({})),
    ];
    let mut replies = Vec::new();

    for (path, body) in calls {
        let reply = client.post(&path, &body).await;
        let value = serde_json::from_str(&reply.body).unwrap_or_default();

        replies.push((path, reply.status, value));
    }

    replies
}

#[tokio::test]
async fn a_user_device_is_refused_every_move_step_and_told_what_makes_it_the_hub() {
    let world = move_world().await;
    let mac = &world.hub.mac;
    let chat = create_conversation(&mac.client()).await;
    let phone = device_client(mac, &mint(mac, "phone", &[]));
    let id = device_id(mac, "phone");
    let command = format!("zenro device hub {id} on");

    for (path, status, body) in step_replies(&phone, chat).await {
        assert_eq!(status, 403, "{path}");
        assert_eq!(body["error"], "hub_only", "{path}");
        assert!(
            body["message"].as_str().unwrap().contains(&command),
            "{path}: {body}"
        );
    }

    let read = format!(
        "/v1/transfers/{}/source-file/patch?offset=0&len=1",
        TransferId::new_v7()
    );

    assert_eq!(phone.get(&read).await.status, 403);
}

#[tokio::test]
async fn the_hub_token_is_not_refused_the_move_steps() {
    let world = move_world().await;
    let mac = &world.hub.mac;
    let chat = create_conversation(&mac.client()).await;
    let hub = device_client(mac, &mint(mac, "vps-hub", &["--hub"]));
    let id = TransferId::new_v7();
    let body = json!({ "target_name": "mac" });
    let locked = hub
        .post(&format!("/v1/transfers/{id}/source/{chat}/lock"), &body)
        .await;

    assert_eq!(locked.status, 200, "{}", locked.body);

    let unlock = format!("/v1/transfers/{id}/source/{chat}/unlock");
    let unlocked = hub.post(&unlock, &json!({})).await;

    assert_eq!(unlocked.status, 200, "{}", unlocked.body);
}

#[tokio::test]
async fn the_host_token_is_refused_every_move_step_and_the_chat_stays_unlocked() {
    let world = move_world().await;
    let mac = &world.hub.mac;
    let host = mac.client();
    let chat = create_conversation(&host).await;

    for (path, status, body) in step_replies(&host, chat).await {
        assert_eq!(status, 403, "{path}");
        assert_eq!(body["error"], "hub_only", "{path}");
    }

    let read = format!(
        "/v1/transfers/{}/source-file/patch?offset=0&len=1",
        TransferId::new_v7()
    );

    assert_eq!(host.get(&read).await.status, 403);

    let renamed = host
        .post(
            &format!("/v1/conversations/{chat}/title"),
            &json!({ "title": "still mine" }),
        )
        .await;

    assert_eq!(renamed.status, 200, "{}", renamed.body);
}

#[tokio::test]
async fn an_existing_device_becomes_the_hub_with_one_command_and_stops_with_another() {
    let world = move_world().await;
    let mac = &world.hub.mac;
    let chat = create_conversation(&mac.client()).await;
    let old = device_client(mac, &mint(mac, "vps-hub", &[]));
    let id = device_id(mac, "vps-hub");
    let data = dir(&mac.data_dir);
    let probe = format!(
        "/v1/transfers/{}/source/{chat}/unlock",
        TransferId::new_v7()
    );

    assert_eq!(old.post(&probe, &json!({})).await.status, 403);

    zenro(&["device", "hub", &id, "on", "--data-dir", data]).unwrap();
    assert_eq!(old.post(&probe, &json!({})).await.status, 200);

    zenro(&["device", "hub", &id, "off", "--data-dir", data]).unwrap();
    assert_eq!(old.post(&probe, &json!({})).await.status, 403);
}

#[tokio::test]
async fn a_move_to_a_machine_that_did_not_mark_the_hub_stops_and_says_what_to_run() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let chat = create_conversation(&hub).await;
    let plain = mint(&world.hub.mac, "plain-hub", &[]);
    let url = format!("http://{}", world.hub.mac.addr);

    add_peer(world.root.path(), &world.hub.hub, "mac", &url, &plain);

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let failed = wait_move(&hub, transfer, &["failed"]).await;

    assert!(
        failed["reason"]
            .as_str()
            .unwrap()
            .contains("zenro device hub"),
        "{failed}"
    );
}

#[tokio::test]
async fn a_user_on_the_hub_cannot_reach_a_peers_move_steps_through_the_proxy() {
    let world = move_world().await;
    let through = world.hub.through("mac");
    let chat = create_conversation(&world.hub.mac.client()).await;
    let id = TransferId::new_v7();
    let reply = through
        .post(
            &format!("/v1/transfers/{id}/source/{chat}/lock"),
            &json!({ "target_name": "mac" }),
        )
        .await;

    assert_eq!(reply.status, 404, "{}", reply.body);
}
