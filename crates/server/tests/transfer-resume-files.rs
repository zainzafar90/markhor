#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_adapter_fake::Point;
use markhor_contract::ids::TransferId;
use serde_json::Value;

use support::client::Client;
use support::hub::hub_client;
use support::transfer_moves::{local, peer, start_move};
use support::transfer_world::{dirty, move_world, pushed_chat};

async fn status_when_staged(mac: &Client, transfer: TransferId) -> Value {
    let started = Instant::now();

    while started.elapsed() < Duration::from_secs(30) {
        let status = mac
            .get(&format!("/v1/transfers/{transfer}/target/status"))
            .await
            .value();

        if status["state"] == "staged" {
            return status;
        }

        tokio::time::sleep(Duration::from_millis(25)).await;
    }

    panic!("the mac never staged the move");
}

#[tokio::test]
async fn the_target_reports_the_file_bytes_it_holds_so_a_resume_can_skip_them() {
    let world = move_world().await;
    let (chat, folder) = pushed_chat(&world, 1).await;

    dirty(&folder);
    world.mac_adapter.barriers().arm(Point::AfterTransferBegin);

    let hub = hub_client(&world.hub.hub, "steps");
    let mac = hub_client(&world.hub.mac, "steps");
    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;

    assert_eq!(
        status_when_staged(&mac, transfer).await["staged_files"],
        Value::Null
    );

    let patch = hub
        .get(&format!(
            "/v1/transfers/{transfer}/source-file/patch?offset=0&len=1048576"
        ))
        .await
        .body;
    let put = mac
        .send(
            "PUT",
            &format!("/v1/transfers/{transfer}/target-file/patch?offset=0"),
            &[],
            Some(&patch),
        )
        .await;

    assert_eq!(put.status, 200, "{}", put.body);

    let held = status_when_staged(&mac, transfer).await["staged_files"].clone();

    assert_eq!(
        held,
        serde_json::json!([{ "name": "patch", "size": patch.len() }])
    );
}
