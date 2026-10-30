#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::devices::{as_device, guest_device, owner_device, start};
use support::hub::{dir, markhor};

#[tokio::test]
async fn the_cli_will_not_revoke_the_last_owner_without_force() {
    let (_root, server) = start();
    let data = dir(&server.data_dir);
    let only = owner_device(&server, "mac").await;

    let refused = markhor(&["device", "revoke", &only.device_id, "--data-dir", data]);

    assert!(refused.unwrap_err().contains("last owner"));
    assert_eq!(
        as_device(&server, &only.token)
            .get("/v1/devices")
            .await
            .status,
        200
    );

    let forced = markhor(&[
        "device",
        "revoke",
        &only.device_id,
        "--force",
        "--data-dir",
        data,
    ]);

    assert!(forced.unwrap().contains("revoked"));
}

#[tokio::test]
async fn racing_cli_revokes_of_two_owners_leave_one() {
    let (_root, server) = start();
    let first = owner_device(&server, "first").await;
    let second = owner_device(&server, "second").await;
    let data = dir(&server.data_dir).to_owned();
    let threads: Vec<_> = [first.device_id, second.device_id]
        .into_iter()
        .map(|id| {
            let data = data.clone();

            std::thread::spawn(move || markhor(&["device", "revoke", &id, "--data-dir", &data]))
        })
        .collect();
    let done = threads
        .into_iter()
        .map(|thread| thread.join().unwrap())
        .filter(|result| result.is_ok())
        .count();

    assert_eq!(done, 1);
}

#[tokio::test]
async fn a_request_does_not_rewrite_the_device_file() {
    let (_root, server) = start();
    let owner = owner_device(&server, "mac").await;
    let file = server.data_dir.join("devices.json");
    let before = std::fs::read(&file).unwrap();

    as_device(&server, &owner.token)
        .get("/v1/environment")
        .await;

    assert_eq!(std::fs::read(&file).unwrap(), before);
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct OldDevice {
    device_id: String,
    name: String,
    created_at_unix: u64,
    token_sha256: String,
    #[serde(default)]
    terminal: bool,
    #[serde(default)]
    hub: bool,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct OldPairing {
    code_sha256: String,
    name: String,
    expires_at_unix: u64,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct OldFile {
    devices: Vec<OldDevice>,
    pairings: Vec<OldPairing>,
}

#[tokio::test]
async fn the_device_file_still_loads_under_the_previous_release() {
    let (_root, server) = start();
    let owner = owner_device(&server, "mac").await;
    let client = as_device(&server, &owner.token);

    guest_device(&server, &client, "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0)").await;
    client
        .post("/v1/devices/pairing-links", &json!({ "name": "pending" }))
        .await;
    client.get("/v1/environment").await;

    let text = std::fs::read_to_string(server.data_dir.join("devices.json")).unwrap();
    let old: OldFile =
        serde_json::from_str(&text).unwrap_or_else(|error| panic!("{error}: {text}"));

    assert_eq!(old.devices.len(), 2);
    assert_eq!(old.pairings.len(), 1);
}
