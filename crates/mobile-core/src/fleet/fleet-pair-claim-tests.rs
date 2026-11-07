use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::fleet::fleet_kit::{ENV_A, ENV_B, Vaults, open, pair_server};
use crate::fleet::fleet_slot::PRIMARY;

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
