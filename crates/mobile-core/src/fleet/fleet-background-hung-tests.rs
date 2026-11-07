use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::fleet::fleet_background::{check_all, refresh_all};
use crate::fleet::fleet_background_kit::{SLOT, silent_origin, two_slots};
use crate::fleet::fleet_kit::Vaults;
use crate::fleet::fleet_slot::PRIMARY;
use crate::session::session_dispatch_kit::Quiet;

#[tokio::test(flavor = "multi_thread")]
async fn a_hung_server_is_cut_off_at_the_limit() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let hung = silent_origin().await;
    let fleet = two_slots(&dir, &vaults, &hung);
    let slots = vec![fleet.inner.slot(SLOT).unwrap()];
    let started = std::time::Instant::now();

    let error = check_all(Duration::from_millis(100), &slots)
        .await
        .unwrap_err();

    assert!(error.to_string().contains("took too long"));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hung_server_does_not_hold_up_the_project_list() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let hung = silent_origin().await;
    let fleet = two_slots(&dir, &vaults, &hung);
    let started = std::time::Instant::now();

    let found = fleet.inner.projects(Duration::from_millis(100)).await;

    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(found.iter().all(|each| !each.online));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hung_server_does_not_hold_up_a_refresh() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let hung = silent_origin().await;
    let fleet = two_slots(&dir, &vaults, &hung);
    let slots = vec![fleet.inner.slot(SLOT).unwrap()];

    slots[0].client.session.ensure_transport().unwrap();

    let started = std::time::Instant::now();
    let error = refresh_all(Duration::from_millis(100), &slots)
        .await
        .unwrap_err();

    assert!(error.to_string().contains("took too long"));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_timed_out_call_stops_its_work() {
    let fleet = MarkhorFleet::demo(Arc::new(Quiet), 1).unwrap();
    let client = fleet.client(PRIMARY.to_owned()).unwrap();
    let finished = Arc::new(AtomicBool::new(false));
    let flag = finished.clone();
    let call = client.run_abortable(async move {
        tokio::time::sleep(Duration::from_millis(150)).await;
        flag.store(true, Ordering::SeqCst);

        Ok(())
    });

    assert!(
        tokio::time::timeout(Duration::from_millis(20), call)
            .await
            .is_err()
    );

    tokio::time::sleep(Duration::from_millis(300)).await;

    assert!(!finished.load(Ordering::SeqCst));
}
