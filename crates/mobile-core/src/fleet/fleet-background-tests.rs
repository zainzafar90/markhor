use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::fleet::fleet_background::{check_all, refresh_all};
use crate::fleet::fleet_kit::{Vaults, offline_origin, open};
use crate::fleet::fleet_slot::{PRIMARY, SlotRecord, read_record};
use crate::session::session_dispatch_kit::Quiet;

const SLOT: &str = "01920000-0000-7000-8000-000000000001";

async fn silent_origin() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());

    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut bytes = vec![0; 1_024];

                while stream.read(&mut bytes).await.is_ok_and(|read| read > 0) {}
            });
        }
    });

    origin
}

fn two_slots(dir: &tempfile::TempDir, vaults: &Arc<Vaults>, second: &str) -> Arc<MarkhorFleet> {
    std::fs::create_dir_all(dir.path().join("servers").join(SLOT)).unwrap();
    vaults.paired(PRIMARY, offline_origin());
    vaults.paired(SLOT, second);

    open(dir.path(), vaults)
}

#[tokio::test(flavor = "multi_thread")]
async fn background_check_is_unpaired_only_with_no_servers_left() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = open(dir.path(), &vaults);

    let error = fleet.background_check().await.unwrap_err();

    assert!(matches!(error, CoreError::Unpaired));
}

#[tokio::test(flavor = "multi_thread")]
async fn every_server_failing_fails_the_check_for_a_retry() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = two_slots(&dir, &vaults, offline_origin());

    let error = fleet.background_check().await.unwrap_err();

    assert!(!matches!(error, CoreError::Unpaired));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failing_server_does_not_hide_the_other_servers_alerts() {
    let fleet = MarkhorFleet::demo(Arc::new(Quiet), 2).unwrap();

    fleet.refresh().await.unwrap();

    let slots = fleet.inner.paired();

    slots[0].client.session.install(None);

    let alerts = fleet.background_check().await.unwrap();

    assert!(!alerts.is_empty());
}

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
async fn told_keys_go_to_the_server_that_raised_them() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = two_slots(&dir, &vaults, offline_origin());
    let id = vaults.paired(SLOT, offline_origin()).pairing_id;

    assert_eq!(fleet.server_for_pairing(id.clone()).as_deref(), Some(SLOT));
    assert!(fleet.confirm_told(id, vec!["key".into()]));
    assert!(!fleet.confirm_told("gone".into(), vec!["key".into()]));
    assert_eq!(fleet.server_for_pairing("gone".into()), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_offline_server_comes_back_with_no_projects_and_marked_offline() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = two_slots(&dir, &vaults, offline_origin());

    let found = fleet.projects().await;

    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|each| !each.online));
    assert!(found.iter().all(|each| each.projects.is_empty()));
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
async fn the_demo_fleet_has_two_named_servers_with_matching_chat_ids() {
    let fleet = MarkhorFleet::demo(Arc::new(Quiet), 2).unwrap();

    fleet.refresh().await.unwrap();

    let names: Vec<String> = fleet.servers().into_iter().map(|each| each.name).collect();
    let inbox = fleet.inbox_snapshot();
    let mac = inbox.cards.iter().filter(|card| card.server_id == PRIMARY);
    let vps = inbox.cards.iter().filter(|card| card.server_id != PRIMARY);

    assert_eq!(names, vec!["Mac", "VPS"]);
    assert!(mac.count() > 0);
    assert!(vps.count() > 0);
    assert!(fleet.projects().await.iter().all(|each| each.online));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_one_server_demo_shows_no_labels() {
    let fleet = MarkhorFleet::demo(Arc::new(Quiet), 1).unwrap();

    fleet.refresh().await.unwrap();

    let inbox = fleet.inbox_snapshot();

    assert!(inbox.cards.iter().all(|card| card.server_name.is_none()));
    assert_eq!(fleet.servers()[0].id, PRIMARY);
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

#[tokio::test(flavor = "multi_thread")]
async fn one_server_can_be_checked_alone() {
    let fleet = MarkhorFleet::demo(Arc::new(Quiet), 2).unwrap();

    fleet.refresh().await.unwrap();

    let vps = fleet.servers()[1].id.clone();
    let alerts = fleet.background_check_server(vps).await.unwrap();

    assert!(!alerts.is_empty());
    assert!(fleet.background_check_server("gone".into()).await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn two_fleets_keep_the_record_readable() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");

    let first = open(dir.path(), &vaults);
    let second = open(dir.path(), &vaults);
    let write = |fleet: Arc<MarkhorFleet>, name: &'static str| {
        std::thread::spawn(move || {
            let slot = fleet.inner.slot(PRIMARY).unwrap();

            for _ in 0..200 {
                slot.save_record(SlotRecord {
                    name: Some(name.to_owned()),
                    ..SlotRecord::default()
                });
            }
        })
    };
    let (one, two) = (write(first, "one"), write(second, "two"));

    one.join().unwrap();
    two.join().unwrap();

    assert!(read_record(dir.path().to_str().unwrap()).name.is_some());
}
