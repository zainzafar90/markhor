#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_adapter_fake::Point;
use markhor_contract::ids::TransferId;

use support::client::Client;
use support::control::reached;
use support::hub::hub_client;
use support::transfer_moves::{local, peer, start_move};
use support::transfer_world::{dirty, move_world, pushed_chat};

async fn staged_on(mac: &Client, transfer: TransferId) {
    let started = Instant::now();

    while started.elapsed() < Duration::from_secs(30) {
        let status = mac
            .get(&format!("/v1/transfers/{transfer}/target/status"))
            .await
            .value();

        if status["state"] == "staged" {
            return;
        }

        tokio::time::sleep(Duration::from_millis(25)).await;
    }

    panic!("the mac never staged the move");
}

#[tokio::test]
async fn two_overlapping_applies_of_one_inbox_apply_once_and_both_answer_the_same_state() {
    let world = move_world().await;
    let (chat, folder) = pushed_chat(&world, 1).await;

    dirty(&folder);
    world.mac_adapter.barriers().arm(Point::AfterTransferBegin);

    let hub = hub_client(&world.hub.hub, "steps");
    let mac = hub_client(&world.hub.mac, "steps");
    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;

    staged_on(&mac, transfer).await;

    let patch = hub
        .get(&format!(
            "/v1/transfers/{transfer}/source-file/patch?offset=0&len=1048576"
        ))
        .await;

    assert_eq!(patch.status, 200, "{}", patch.body);

    let put = mac
        .send(
            "PUT",
            &format!("/v1/transfers/{transfer}/target-file/patch?offset=0"),
            &[],
            Some(&patch.body),
        )
        .await;

    assert_eq!(put.status, 200, "{}", put.body);

    let path = format!("/v1/transfers/{transfer}/target/apply");
    let body = serde_json::json!({});
    let (first, second) = tokio::join!(mac.post(&path, &body), mac.post(&path, &body));

    assert_eq!(first.status, 200, "{}", first.body);
    assert_eq!(second.status, 200, "{}", second.body);
    assert_eq!(first.value()["state"], "applied");
    assert_eq!(second.value()["state"], "applied");
}

#[tokio::test]
async fn a_patch_put_waits_out_a_running_apply_and_is_then_refused() {
    let world = move_world().await;
    let (chat, folder) = pushed_chat(&world, 1).await;

    dirty(&folder);
    world.mac_adapter.barriers().arm(Point::AfterTransferBegin);

    let hub = hub_client(&world.hub.hub, "steps");
    let mac = hub_client(&world.hub.mac, "steps");
    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;

    staged_on(&mac, transfer).await;

    let patch = hub
        .get(&format!(
            "/v1/transfers/{transfer}/source-file/patch?offset=0&len=1048576"
        ))
        .await
        .body;
    let put_path = format!("/v1/transfers/{transfer}/target-file/patch?offset=0");

    assert_eq!(
        mac.send("PUT", &put_path, &[], Some(&patch)).await.status,
        200
    );
    world.mac_adapter.barriers().arm(Point::AfterPatchSeal);

    let body = serde_json::json!({});
    let apply_path = format!("/v1/transfers/{transfer}/target/apply");
    let applying = mac.post(&apply_path, &body);
    let racing = async {
        reached(&world.mac_adapter.barriers(), Point::AfterPatchSeal).await;

        let swap = mac.send("PUT", &put_path, &[], Some(&patch));
        let early = tokio::time::timeout(Duration::from_millis(400), swap).await;

        assert!(early.is_err(), "the PUT went through while the apply ran");
        world.mac_adapter.barriers().release(Point::AfterPatchSeal);
    };
    let (applied, ()) = tokio::join!(applying, racing);

    assert_eq!(applied.status, 200, "{}", applied.body);

    let late = mac.send("PUT", &put_path, &[], Some(&patch)).await;

    assert_ne!(late.status, 200, "{}", late.body);
}

#[tokio::test]
async fn a_same_size_patch_with_a_changed_byte_is_refused_by_its_hash() {
    let world = move_world().await;
    let (chat, folder) = pushed_chat(&world, 1).await;

    dirty(&folder);
    world.mac_adapter.barriers().arm(Point::AfterTransferBegin);

    let hub = hub_client(&world.hub.hub, "steps");
    let mac = hub_client(&world.hub.mac, "steps");
    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;

    staged_on(&mac, transfer).await;

    let patch = hub
        .get(&format!(
            "/v1/transfers/{transfer}/source-file/patch?offset=0&len=1048576"
        ))
        .await
        .body;
    let patch = patch.replace("the vps", "the vqs");

    assert!(patch.contains("the vqs"));

    let put_path = format!("/v1/transfers/{transfer}/target-file/patch?offset=0");

    assert_eq!(
        mac.send("PUT", &put_path, &[], Some(&patch)).await.status,
        200
    );

    let applied = mac
        .post(
            &format!("/v1/transfers/{transfer}/target/apply"),
            &serde_json::json!({}),
        )
        .await;

    assert_ne!(applied.status, 200, "{}", applied.body);
    assert!(applied.body.contains("hash"), "{}", applied.body);
}
