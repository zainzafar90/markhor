use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::ffi::ffi_traits::{CredentialVault, VaultError, VaultFactory};
use crate::fleet::fleet_kit::{FlakyVault, OneFlaky, Vaults, config, open, pair_server};
use crate::fleet::fleet_pair::{Choice, choose_slot};
use crate::fleet::fleet_slot::{PRIMARY, SlotRecord, list_slots, read_record, slot_dir};
use crate::pair::pair_record::{Pairing, encode};
use crate::session::session_dispatch_kit::Quiet;

const ENV_A: &str = "01920000-0000-7000-8000-00000000000a";
const ENV_B: &str = "01920000-0000-7000-8000-00000000000b";

fn saved(slot: &str, id: &str, origin: &str) -> (String, SlotRecord, bool) {
    let record = SlotRecord {
        environment_id: Some(id.into()),
        name: None,
        origin: Some(origin.into()),
    };

    (slot.into(), record, true)
}

fn empty(slot: &str) -> (String, SlotRecord, bool) {
    (slot.into(), SlotRecord::default(), false)
}

fn dir_text(dir: &tempfile::TempDir) -> &str {
    dir.path().to_str().unwrap()
}

#[test]
fn the_same_id_at_a_new_address_replaces_that_server() {
    let slots = [saved("a", "env-a", "https://a")];

    assert_eq!(
        choose_slot(&slots, "env-a", "https://new"),
        Choice::Existing {
            slot: "a".into(),
            same_server: true
        }
    );
}

#[test]
fn a_new_id_at_a_saved_address_replaces_that_row() {
    let slots = [saved("a", "env-a", "https://a")];

    assert_eq!(
        choose_slot(&slots, "env-new", "https://a"),
        Choice::Existing {
            slot: "a".into(),
            same_server: false
        }
    );
}

#[test]
fn an_empty_slot_is_reused_before_a_new_one() {
    let slots = [empty(PRIMARY), saved("a", "env-a", "https://a")];

    assert_eq!(
        choose_slot(&slots, "env-new", "https://new"),
        Choice::Empty {
            slot: PRIMARY.into()
        }
    );
}

#[test]
fn a_new_server_with_every_slot_full_gets_a_new_slot() {
    let slots = [saved(PRIMARY, "env-a", "https://a")];

    assert_eq!(choose_slot(&slots, "env-b", "https://b"), Choice::New);
}

#[test]
fn an_empty_slots_old_record_never_matches() {
    let mut stale = saved("a", "env-a", "https://a");

    stale.2 = false;

    assert_eq!(
        choose_slot(&[stale], "env-a", "https://a"),
        Choice::Empty { slot: "a".into() }
    );
}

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

#[tokio::test(flavor = "multi_thread")]
async fn a_moved_server_is_named_so_the_change_can_be_seen() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = open(dir.path(), &vaults);
    let first = pair_server(ENV_A, true).await;
    let moved = pair_server(ENV_A, true).await;

    let added = fleet.pair_claim(first.link("one")).await.unwrap();
    let again = fleet.pair_claim(moved.link("two")).await.unwrap();

    assert_eq!(added.replaced, None);
    assert!(again.replaced.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_second_add_during_an_add_is_refused_and_spends_no_code() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = open(dir.path(), &vaults);
    let slow = pair_server(ENV_A, false).await;
    let other = pair_server(ENV_B, true).await;
    let first = {
        let (fleet, link) = (fleet.clone(), slow.link("one"));

        tokio::spawn(async move { fleet.pair_claim(link).await })
    };

    slow.arrived.notified().await;

    let refused = fleet.pair_claim(other.link("two")).await.unwrap_err();

    assert!(refused.to_string().contains("already in progress"));
    assert_eq!(other.claims.load(Ordering::SeqCst), 0);

    slow.hold.add_permits(1);
    first.await.unwrap().unwrap();
    assert_eq!(fleet.servers().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn removing_one_server_wipes_only_its_folder_and_vault_entry() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");

    let fleet = open(dir.path(), &vaults);
    let server = pair_server(ENV_B, true).await;
    let id = fleet
        .pair_claim(server.link("code"))
        .await
        .unwrap()
        .server_id;

    fleet.remove(id.clone()).unwrap();

    assert_eq!(fleet.servers().len(), 1);
    assert_eq!(fleet.servers()[0].id, PRIMARY);
    assert!(vaults.slot(PRIMARY).0.lock().unwrap().is_some());
    assert_eq!(
        *vaults.slot(&id).0.lock().unwrap(),
        None,
        "its token is gone"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lost_slot_is_not_reused_while_its_screens_may_be_open() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = open(dir.path(), &vaults);
    let first = pair_server(ENV_A, true).await;
    let next = pair_server(ENV_B, true).await;

    let old = fleet.pair_claim(first.link("one")).await.unwrap().server_id;

    fleet.remove(old.clone()).unwrap();

    let new = fleet.pair_claim(next.link("two")).await.unwrap().server_id;

    assert_ne!(old, new);
    assert!(fleet.client(old).is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_401_on_one_server_drops_only_that_server() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    vaults.paired(&id, "https://vps.test");

    let fleet = open(dir.path(), &vaults);
    let client = fleet.client(id.clone()).unwrap();

    client.resume();

    let epoch = client.session.lock().epoch;

    assert!(client.session.unpaired_if(epoch));
    fleet.inner.note_slot(&id);

    let left: Vec<String> = fleet.servers().into_iter().map(|each| each.id).collect();

    assert_eq!(left, vec![PRIMARY.to_owned()]);
    assert!(vaults.slot(PRIMARY).0.lock().unwrap().is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_owed_wipe_after_a_crash_is_paid_for_that_slot_only() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    vaults.paired(&id, "https://vps.test");

    let fleet = open(dir.path(), &vaults);

    fleet
        .client(id.clone())
        .unwrap()
        .session
        .owe_wipe()
        .unwrap();

    assert!(fleet.client(id).unwrap().session.wipe_owed());
    assert!(
        !fleet
            .client(PRIMARY.to_owned())
            .unwrap()
            .session
            .wipe_owed()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_removal_by_another_fleet_refuses_the_running_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let server = pair_server(ENV_A, false).await;

    vaults.paired(PRIMARY, &server.origin);

    let fleet = open(dir.path(), &vaults);
    let other = open(dir.path(), &vaults);
    let running = {
        let (fleet, link) = (fleet.clone(), server.link("code"));

        tokio::spawn(async move { fleet.pair_claim(link).await })
    };

    server.arrived.notified().await;
    other.remove(PRIMARY.to_owned()).unwrap();
    server.hold.add_permits(1);

    assert!(running.await.unwrap().is_err());
    assert!(fleet.pairing_ticket(PRIMARY.to_owned()).is_none());
}

struct NewSlotsFail(Arc<Vaults>);

impl VaultFactory for NewSlotsFail {
    fn vault(&self, slot: String) -> Arc<dyn CredentialVault> {
        if slot == PRIMARY {
            return self.0.slot(&slot);
        }

        Arc::new(NoRoom)
    }
}

struct NoRoom;

impl CredentialVault for NoRoom {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(None)
    }

    fn save(&self, _record: String) -> Result<(), VaultError> {
        Err(VaultError::Transient {
            reason: "no room".into(),
        })
    }

    fn clear(&self) -> Result<(), VaultError> {
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_server_keeps_its_code_when_its_storage_is_broken() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");

    let factory = Arc::new(NewSlotsFail(vaults));
    let fleet = MarkhorFleet::new(config(dir.path()), factory, Arc::new(Quiet)).unwrap();
    let server = pair_server(ENV_B, true).await;

    assert!(fleet.pair_claim(server.link("code")).await.is_err());
    assert_eq!(server.claims.load(Ordering::SeqCst), 0);
    assert_eq!(fleet.servers().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_removed_slot_is_not_prepared_again() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    vaults.paired(&id, "https://vps.test");

    let fleet = open(dir.path(), &vaults);

    fleet.remove(id.clone()).unwrap();

    let server = pair_server(ENV_B, true).await;

    fleet.pair_claim(server.link("code")).await.unwrap();

    assert!(vaults.slot(&id).0.lock().unwrap().is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pruned_slot_leaves_no_vault_entry() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();
    vaults.slot(&id).save(encode(None).unwrap()).unwrap();

    open(dir.path(), &vaults).inner.prune_empty_slots();

    assert!(vaults.slot(&id).0.lock().unwrap().is_none());
    assert_eq!(list_slots(dir_text(&dir)), vec![PRIMARY.to_owned()]);
}

#[tokio::test(flavor = "multi_thread")]
async fn pairing_leaves_an_unreadable_server_and_its_folder_alone() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    vaults.slot(&id).save("not a pairing".into()).unwrap();

    let fleet = open(dir.path(), &vaults);
    let server = pair_server(ENV_B, true).await;
    let placed = fleet.pair_claim(server.link("code")).await.unwrap();

    assert_ne!(placed.server_id, id);
    assert_eq!(
        vaults.slot(&id).0.lock().unwrap().as_deref(),
        Some("not a pairing")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn cleanup_keeps_a_slot_that_gained_a_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();

    let fleet = open(dir.path(), &vaults);
    let slot = fleet.inner.slot(&id).unwrap();

    vaults.paired(&id, "https://vps.test");
    fleet.inner.discard(&slot);

    assert!(vaults.slot(&id).0.lock().unwrap().is_some());
    assert!(std::path::Path::new(&slot.dir).exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn resuming_keeps_an_unreadable_second_server_and_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();
    let folder = dir.path().join("servers").join(&id);

    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("outbox-marker"), "unsent").unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    vaults.slot(&id).save("not a pairing".into()).unwrap();

    let fleet = open(dir.path(), &vaults);

    fleet.resume();

    let reopened = open(dir.path(), &vaults);

    reopened.inner.prune_empty_slots();

    assert_eq!(
        vaults.slot(&id).0.lock().unwrap().as_deref(),
        Some("not a pairing")
    );
    assert!(folder.join("outbox-marker").exists());
}

struct BusySlot {
    vaults: Arc<Vaults>,
    id: String,
    busy: Arc<FlakyVault>,
}

impl VaultFactory for BusySlot {
    fn vault(&self, slot: String) -> Arc<dyn CredentialVault> {
        if slot == self.id {
            return self.busy.clone();
        }

        self.vaults.slot(&slot)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_vault_that_recovers_is_not_taken_for_an_empty_slot() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let id = uuid::Uuid::now_v7().to_string();
    let busy = Arc::new(FlakyVault::default());
    let pairing = Pairing::new("https://vps.test".into(), Some("token".into()));
    let saved = encode(Some(&pairing)).unwrap();

    std::fs::create_dir_all(dir.path().join("servers").join(&id)).unwrap();
    vaults.paired(PRIMARY, "https://mac.test");
    busy.save(saved.clone()).unwrap();
    busy.busy.store(true, Ordering::SeqCst);

    let factory = Arc::new(BusySlot {
        vaults,
        id: id.clone(),
        busy: busy.clone(),
    });
    let fleet = MarkhorFleet::new(config(dir.path()), factory, Arc::new(Quiet)).unwrap();
    let server = pair_server(ENV_B, true).await;

    busy.busy.store(false, Ordering::SeqCst);

    let placed = fleet.pair_claim(server.link("code")).await.unwrap();

    assert_ne!(placed.server_id, id);
    assert_eq!(busy.load().unwrap(), Some(saved));
}
