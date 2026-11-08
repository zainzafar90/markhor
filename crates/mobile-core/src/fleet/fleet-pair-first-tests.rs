use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::fleet::fleet_kit::{
    ENV_A, ENV_B, FlakyVault, OneFlaky, Vaults, config, dir_text, open, pair_server,
};
use crate::fleet::fleet_slot::{PRIMARY, list_slots, read_record, slot_dir};
use crate::session::session_dispatch_kit::Quiet;

#[tokio::test(flavor = "multi_thread")]
async fn a_first_server_lands_in_the_primary_slot() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = open(dir.path(), &vaults);
    let server = pair_server(ENV_A, true).await;

    let id = fleet
        .pair_claim(server.link("code"))
        .await
        .unwrap()
        .server_id;

    assert_eq!(id, PRIMARY);
    assert_eq!(fleet.servers().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_second_server_leaves_the_first_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");

    let before = vaults.slot(PRIMARY).0.lock().unwrap().clone();
    let fleet = open(dir.path(), &vaults);
    let server = pair_server(ENV_B, true).await;

    let id = fleet
        .pair_claim(server.link("code"))
        .await
        .unwrap()
        .server_id;

    assert_ne!(id, PRIMARY);
    assert_eq!(fleet.servers().len(), 2);
    assert_eq!(*vaults.slot(PRIMARY).0.lock().unwrap(), before);

    let record = read_record(&slot_dir(dir_text(&dir), &id));

    assert_eq!(record.environment_id.as_deref(), Some(ENV_B));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_same_server_twice_is_one_row() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = open(dir.path(), &vaults);
    let first = pair_server(ENV_A, true).await;
    let moved = pair_server(ENV_A, true).await;

    let id = fleet.pair_claim(first.link("one")).await.unwrap().server_id;
    let again = fleet.pair_claim(moved.link("two")).await.unwrap().server_id;

    assert_eq!(id, again);
    assert_eq!(fleet.servers().len(), 1);
    assert_eq!(list_slots(dir_text(&dir)).len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_crash_after_the_claim_leaves_saved_servers_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let stranded = uuid::Uuid::now_v7().to_string();

    vaults.paired(PRIMARY, "https://mac.test");
    std::fs::create_dir_all(dir.path().join("servers").join(&stranded)).unwrap();

    let fleet = open(dir.path(), &vaults);
    let server = pair_server(ENV_B, true).await;

    assert_eq!(fleet.servers().len(), 1);

    let outcome = fleet.pair_claim(server.link("code")).await.unwrap();

    assert_eq!(outcome.server_id, stranded);
    assert_eq!(list_slots(dir_text(&dir)).len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_empty_slot_folder_is_removed_at_launch() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let stranded = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(dir.path().join("servers").join(&stranded)).unwrap();

    let fleet = open(dir.path(), &vaults);

    assert_eq!(
        list_slots(dir_text(&dir)).len(),
        2,
        "opening removes nothing"
    );

    fleet.prune_empty_slots();

    assert_eq!(list_slots(dir_text(&dir)).len(), 1);
    assert!(fleet.inner.slot(&stranded).is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unreadable_pairing_keeps_its_folder_and_unsent_messages() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();
    let folder = dir.path().join("servers").join(&id);

    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("outbox.json"), "[]").unwrap();
    *vaults.slot(&id).0.lock().unwrap() = Some("not a pairing".to_owned());

    let fleet = open(dir.path(), &vaults);

    fleet.prune_empty_slots();

    assert!(folder.join("outbox.json").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_removal_during_a_claim_refuses_the_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");

    let fleet = open(dir.path(), &vaults);
    let slow = pair_server(ENV_A, false).await;
    let adding = {
        let (fleet, link) = (fleet.clone(), slow.link("one"));

        tokio::spawn(async move { fleet.pair_claim(link).await })
    };

    slow.arrived.notified().await;
    fleet.remove(PRIMARY.to_owned()).unwrap();
    slow.hold.add_permits(1);

    let refused = adding.await.unwrap().unwrap_err();

    assert!(refused.to_string().contains("removed"));
    assert!(fleet.servers().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_storage_problem_is_found_before_the_code_is_spent() {
    let dir = tempfile::tempdir().unwrap();
    let flaky = Arc::new(FlakyVault::default());
    let fleet = MarkhorFleet::new(
        config(dir.path()),
        Arc::new(OneFlaky(flaky.clone())),
        Arc::new(Quiet),
    )
    .unwrap();
    let server = pair_server(ENV_A, true).await;

    flaky.busy.store(true, Ordering::SeqCst);

    assert!(fleet.pair_claim(server.link("one")).await.is_err());
    assert_eq!(server.claims.load(Ordering::SeqCst), 0);
}
