#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_contract::reply::ErrorCode;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use support::devices::{as_device, devices, error_of, guest_device, owner_device, start};
use support::hub::{dir, hub_client, markhor};
use support::script_flow::{script, set_scripts};
use support::workspace::{home, make_repo, open_project};

#[tokio::test]
async fn only_an_owner_or_the_host_may_replace_project_scripts() {
    let (_root, server) = start();
    let owner = owner_device(&server, "mac").await;
    let owner_client = as_device(&server, &owner.token);
    let guest = as_device(
        &server,
        &guest_device(&server, &owner_client, "").await.token,
    );
    let hub = hub_client(&server, "hub");
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&server.client(), &repo).await;
    let scripts = json!([script("setup", "echo hi", 30)]);

    for refused in [&guest, &hub] {
        let reply = set_scripts(refused, project, scripts.clone()).await;

        assert_eq!(reply.status, 403, "{}", reply.body);
        assert_eq!(error_of(&reply), ErrorCode::OwnerOnly);
    }

    assert_eq!(
        set_scripts(&owner_client, project, scripts.clone())
            .await
            .status,
        200
    );
    assert_eq!(
        set_scripts(&server.client(), project, scripts).await.status,
        200
    );
    assert_eq!(
        guest
            .get(&format!("/v1/projects/{project}/scripts"))
            .await
            .status,
        200
    );
}

/* sends the head and half a body, so the handler is waiting on the rest */
async fn held_rename(server: &support::server::TestServer, token: &str, target: &str) -> TcpStream {
    let body = r#"{"name":"taken-over"}"#;
    let head = format!(
        "POST /v1/devices/{target}/rename HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        server.addr,
        body.len()
    );
    let mut stream = TcpStream::connect(server.addr).await.unwrap();

    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(&body.as_bytes()[..8]).await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;

    stream
}

async fn finish_rename(mut stream: TcpStream) -> String {
    stream
        .write_all(br#"{"name":"taken-over"}"#.split_at(8).1)
        .await
        .unwrap();

    let mut reply = String::new();

    stream.read_to_string(&mut reply).await.unwrap();

    reply
}

#[tokio::test]
async fn an_owner_revoked_or_demoted_mid_request_cannot_finish_the_change() {
    let (_root, server) = start();
    let data = dir(&server.data_dir);
    let second = owner_device(&server, "second").await;
    let guest = guest_device(&server, &as_device(&server, &second.token), "").await;

    for demote in [false, true] {
        let first = owner_device(&server, &format!("first-{demote}")).await;
        let held = held_rename(&server, &first.token, &guest.device_id).await;

        match demote {
            true => markhor(&[
                "device",
                "owner",
                &first.device_id,
                "off",
                "--data-dir",
                data,
            ]),
            false => markhor(&["device", "revoke", &first.device_id, "--data-dir", data]),
        }
        .unwrap();

        let reply = finish_rename(held).await;

        assert!(reply.contains(" 403 "), "demote={demote}: {reply}");
        assert!(reply.contains("owner_only"), "demote={demote}: {reply}");

        let names: Vec<String> = devices(&as_device(&server, &second.token))
            .await
            .devices
            .into_iter()
            .map(|row| row.name)
            .collect();

        assert!(!names.contains(&"taken-over".to_owned()), "{names:?}");

        markhor(&[
            "device",
            "owner",
            &first.device_id,
            "on",
            "--data-dir",
            data,
        ])
        .ok();
    }
}

#[tokio::test]
async fn a_guest_flooding_posts_cannot_block_an_owner_revoke() {
    let (_root, server) = start();
    let owner = owner_device(&server, "mac").await;
    let owner_client = as_device(&server, &owner.token);
    let guest = guest_device(&server, &owner_client, "").await;
    let spare = guest_device(&server, &owner_client, "").await;
    let flood = as_device(&server, &guest.token);
    let path = format!("/v1/devices/{}/revoke", owner.device_id);

    for _ in 0..140 {
        flood.post(&path, &json!({})).await;
    }

    let revoke = owner_client
        .post(
            &format!("/v1/devices/{}/revoke", spare.device_id),
            &json!({}),
        )
        .await;

    assert_eq!(revoke.status, 200, "{}", revoke.body);
}

#[tokio::test]
async fn one_owner_flooding_device_changes_is_limited_but_not_another_owner() {
    let (_root, server) = start();
    let busy = owner_device(&server, "busy").await;
    let calm = owner_device(&server, "calm").await;
    let busy_client = as_device(&server, &busy.token);
    let path = format!("/v1/devices/{}/rename", busy.device_id);
    let mut limited = false;

    for _ in 0..140 {
        let reply = busy_client.post(&path, &json!({ "name": "busy" })).await;

        limited |= reply.status == 429;
    }

    let calm_reply = as_device(&server, &calm.token)
        .post(&path, &json!({ "name": "calm-edit" }))
        .await;

    assert!(limited, "140 changes in a burst were never limited");
    assert_eq!(calm_reply.status, 200, "{}", calm_reply.body);
}
