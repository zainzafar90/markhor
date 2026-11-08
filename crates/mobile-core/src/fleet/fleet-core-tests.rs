use std::sync::Arc;

use crate::fleet::fleet_kit::{Vaults, open};
use crate::fleet::fleet_slot::{PRIMARY, SlotRecord, read_record, slot_dir};

const SLOT: &str = "01920000-0000-7000-8000-000000000001";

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
