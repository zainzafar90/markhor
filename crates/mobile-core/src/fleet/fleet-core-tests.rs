use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::fleet::fleet_kit::{FlakyVault, OneFlaky, Vaults, config, open};
use crate::fleet::fleet_names::display_names;
use crate::fleet::fleet_slot::{PRIMARY, SlotRecord, read_record, slot_dir};
use crate::pair::pair_record::Pairing;
use crate::session::session_check_kit::save_pairing;
use crate::session::session_dispatch_kit::Quiet;

const SLOT: &str = "01920000-0000-7000-8000-000000000001";

fn row(slot: &str, name: Option<&str>, host: &str) -> (String, Option<String>, String) {
    (slot.into(), name.map(str::to_owned), host.into())
}

#[test]
fn matching_names_gain_their_host() {
    let names = display_names(&[
        row("a", Some("Mac"), "a.ts.net"),
        row("b", Some("Mac"), "b.ts.net"),
    ]);

    assert_eq!(names[0].1, "Mac (a.ts.net)");
    assert_eq!(names[1].1, "Mac (b.ts.net)");
}

#[test]
fn a_missing_machine_name_falls_back_to_the_host() {
    let names = display_names(&[row("a", None, "a.ts.net")]);

    assert_eq!(names[0].1, "a.ts.net");
}

#[tokio::test]
async fn two_servers_on_one_host_show_their_ports() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    std::fs::create_dir_all(dir.path().join("servers").join(SLOT)).unwrap();
    vaults.paired(PRIMARY, "https://box.test:7420");
    vaults.paired(SLOT, "https://box.test:7421");

    let fleet = open(dir.path(), &vaults);
    let names: Vec<String> = fleet.servers().into_iter().map(|each| each.name).collect();

    assert_eq!(names, vec!["box.test:7420", "box.test:7421"]);
}

#[test]
fn different_names_stay_short() {
    let names = display_names(&[
        row("a", Some("Mac"), "a.ts.net"),
        row("b", Some("VPS"), "b.ts.net"),
    ]);

    assert_eq!(names[1].1, "VPS");
}

#[tokio::test]
async fn a_saved_single_pairing_appears_as_one_server_with_nothing_migrated() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");

    let fleet = open(dir.path(), &vaults);
    let servers = fleet.servers();

    assert_eq!(servers.len(), 1);
    assert_eq!(servers[0].id, PRIMARY);
    assert_eq!(servers[0].host, "mac.test");
    assert!(!dir.path().join("servers").exists());
}

#[tokio::test]
async fn no_pairing_means_no_servers_and_a_primary_client_still_exists() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = open(dir.path(), &vaults);

    assert!(fleet.servers().is_empty());
    assert!(fleet.inner.slot(PRIMARY).is_some());
}

#[tokio::test]
async fn an_unpaired_slot_gives_no_client() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = open(dir.path(), &vaults);

    assert!(fleet.client(PRIMARY.to_owned()).is_none());
}

fn flaky_fleet(dir: &tempfile::TempDir) -> (Arc<FlakyVault>, Arc<MarkhorFleet>) {
    let flaky = Arc::new(FlakyVault::default());
    let pairing = Pairing::new("https://mac.test".to_owned(), Some("token".to_owned()));

    save_pairing(&flaky.inner, &pairing);

    let fleet = MarkhorFleet::new(
        config(dir.path()),
        Arc::new(OneFlaky(flaky.clone())),
        Arc::new(Quiet),
    )
    .unwrap();

    (flaky, fleet)
}

#[tokio::test]
async fn a_busy_keychain_later_does_not_unpair_a_server() {
    let dir = tempfile::tempdir().unwrap();
    let (flaky, fleet) = flaky_fleet(&dir);

    fleet.inner.note_slot(PRIMARY);

    let saved = read_record(dir.path().to_str().unwrap());

    flaky.busy.store(true, Ordering::SeqCst);
    fleet.inner.note_slot(PRIMARY);

    assert_eq!(fleet.servers().len(), 1);
    assert_eq!(read_record(dir.path().to_str().unwrap()), saved);
}

#[tokio::test]
async fn a_busy_keychain_at_launch_keeps_the_server() {
    let dir = tempfile::tempdir().unwrap();
    let flaky = Arc::new(FlakyVault::default());

    flaky.busy.store(true, Ordering::SeqCst);

    let fleet = MarkhorFleet::new(
        config(dir.path()),
        Arc::new(OneFlaky(flaky)),
        Arc::new(Quiet),
    )
    .unwrap();

    assert_eq!(fleet.servers().len(), 1);
}

#[tokio::test]
async fn a_busy_keychain_fails_the_background_check_for_a_retry() {
    let dir = tempfile::tempdir().unwrap();
    let flaky = Arc::new(FlakyVault::default());

    flaky.busy.store(true, Ordering::SeqCst);

    let fleet = MarkhorFleet::new(
        config(dir.path()),
        Arc::new(OneFlaky(flaky)),
        Arc::new(Quiet),
    )
    .unwrap();
    let error = fleet.background_check().await.unwrap_err();

    assert!(!matches!(error, CoreError::Unpaired));
}

#[tokio::test]
async fn a_second_slot_on_disk_opens_with_its_own_vault() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    std::fs::create_dir_all(dir.path().join("servers").join(SLOT)).unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    vaults.paired(SLOT, "https://vps.test");

    let fleet = open(dir.path(), &vaults);
    let hosts: Vec<String> = fleet.servers().into_iter().map(|each| each.host).collect();

    assert_eq!(hosts, vec!["mac.test", "vps.test"]);
    assert!(fleet.client("missing".to_owned()).is_none());
}

#[tokio::test]
async fn a_damaged_record_still_opens_the_server_and_shows_its_host() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");
    std::fs::write(dir.path().join("server.json"), "{").unwrap();

    let fleet = open(dir.path(), &vaults);

    assert_eq!(fleet.servers()[0].name, "mac.test");
}

#[tokio::test]
async fn an_unpaired_slot_clears_its_saved_record() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");

    let fleet = open(dir.path(), &vaults);

    fleet.inner.note_slot(PRIMARY);
    fleet.remove(PRIMARY.to_owned()).unwrap();

    assert!(fleet.servers().is_empty());
    assert_eq!(
        read_record(&slot_dir(dir.path().to_str().unwrap(), PRIMARY)),
        SlotRecord::default()
    );
}

#[tokio::test]
async fn a_replaced_pairing_refuses_its_old_ticket() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");

    let fleet = open(dir.path(), &vaults);
    let ticket = fleet.pairing_ticket(PRIMARY.to_owned()).unwrap();

    assert!(
        fleet
            .client_for_ticket(PRIMARY.to_owned(), ticket.clone())
            .is_some()
    );

    vaults.paired(PRIMARY, "https://mac.test");

    assert!(
        fleet
            .client_for_ticket(PRIMARY.to_owned(), ticket)
            .is_none()
    );
}

#[tokio::test]
async fn a_removed_server_has_no_ticket() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");

    let fleet = open(dir.path(), &vaults);

    fleet.remove(PRIMARY.to_owned()).unwrap();

    assert_eq!(fleet.pairing_ticket(PRIMARY.to_owned()), None);
}
