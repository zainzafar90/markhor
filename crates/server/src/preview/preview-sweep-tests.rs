use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use zenro_contract::preview::SlotState;

use super::test_raw::*;
use super::test_rig::*;
use crate::access::device_store::{mint_device, revoke_device};
use crate::preview::listener_check::{Rows, system_reader};
use crate::preview::slot::Limits;

#[tokio::test]
async fn a_slot_with_no_request_for_the_idle_time_closes() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let limits = Limits {
        idle: Duration::from_millis(150),
        ..Limits::default()
    };
    let rig = Rig::with(limits);
    let slot = rig.open(&up).await;

    tokio::time::sleep(Duration::from_millis(300)).await;

    assert!(!rig.previews.sweep().await);
    assert!(rig.previews.list(rig.chat).await.is_empty());
    assert!(refused(slot.gateway_port).await);
}

#[tokio::test]
async fn a_revoked_device_loses_its_preview_cookie_at_the_next_sweep_but_the_host_keeps_its() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let phone = mint_device(rig.dir.path(), "phone").unwrap();
    let slot = rig.open(&up).await;
    let phone_cookie = rig.sign_in(&slot, Some(&phone.device_id), "/").await;
    let host_cookie = rig.sign_in(&slot, None, "/").await;
    let port = slot.gateway_port;
    let status = |cookie: String| async move { raw(port, &get("/", Some(&cookie))).await.status };

    assert_eq!(status(phone_cookie.clone()).await, 200);
    assert!(revoke_device(rig.dir.path(), &phone.device_id).unwrap());
    assert!(rig.previews.sweep().await);
    assert_eq!(status(phone_cookie).await, 401);
    assert_eq!(status(host_cookie).await, 200);
}

#[tokio::test]
async fn a_dev_server_process_that_exits_marks_its_slot_stopped() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    let opened = rig
        .previews
        .open(rig.chat, found(&up, child.id()))
        .await
        .unwrap();

    child.kill().unwrap();
    child.wait().unwrap();
    rig.previews.sweep().await;

    let slots = rig.previews.list(rig.chat).await;

    assert_eq!(opened.slot.state, SlotState::Running);
    assert_eq!(slots[0].state, SlotState::Stopped);
}

#[tokio::test]
async fn a_live_process_that_no_longer_holds_the_port_stops_the_slot() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    let opened = rig
        .previews
        .open(rig.chat, found(&up, child.id()))
        .await
        .unwrap();
    let cookie = rig.sign_in(&opened.slot, None, "/").await;
    let reply = raw(opened.slot.gateway_port, &get("/", Some(&cookie))).await;
    let slots = rig.previews.list(rig.chat).await;

    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(slots[0].state, SlotState::Stopped);
    assert_eq!(reply.status, 502);
    assert!(up.heads().is_empty());
}

static UNREADABLE: AtomicBool = AtomicBool::new(false);
static READS: AtomicUsize = AtomicUsize::new(0);

fn flaky_reader(pids: Vec<u32>) -> Rows {
    READS.fetch_add(1, Ordering::SeqCst);

    match UNREADABLE.load(Ordering::SeqCst) {
        true => Box::pin(async { None }),
        false => system_reader(pids),
    }
}

#[tokio::test]
async fn an_unreadable_listener_table_refuses_forwarding_until_it_reads_again() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::reading(Limits::default(), flaky_reader);
    let slot = rig.open(&up).await;
    let cookie = rig.sign_in(&slot, None, "/").await;
    let status = || async {
        raw(slot.gateway_port, &get("/", Some(&cookie)))
            .await
            .status
    };

    UNREADABLE.store(true, Ordering::SeqCst);

    assert_eq!(status().await, 503);
    assert!(up.heads().is_empty());

    UNREADABLE.store(false, Ordering::SeqCst);
    READS.store(0, Ordering::SeqCst);

    assert_eq!(status().await, 200);
    assert_eq!(status().await, 200);
    assert_eq!(READS.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_process_that_still_holds_its_port_keeps_its_slot() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();

    rig.open(&up).await;
    rig.previews.sweep().await;

    assert_eq!(
        rig.previews.list(rig.chat).await[0].state,
        SlotState::Running
    );
}
