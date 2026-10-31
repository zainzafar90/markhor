use std::sync::Arc;

use crate::cache::cache_alerts;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::session::session_check_kit::{MemVault, client, pairing, save_pairing, stub};

#[tokio::test]
async fn a_late_401_for_the_old_pairing_leaves_the_new_pairings_data_alone() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let vault = Arc::new(MemVault::default());
    let (old, new) = (pairing("https://a.test"), pairing("https://b.test"));
    let (script, _) = stub(None);
    let check = client(dir.path(), &vault, &old, script);
    let (quiet, _) = stub(None);
    let app = client(dir.path(), &vault, &new, quiet);

    save_pairing(&vault, &new);
    cache_alerts::save(path, &new.pairing_id, &["kept".to_owned()].into()).unwrap();
    std::fs::write(dir.path().join("drafts.json"), "b-drafts").unwrap();
    std::fs::write(dir.path().join("outbox.json"), "b-outbox").unwrap();

    let late = check.check_attention().await;

    assert!(matches!(late, Err(CoreError::Offline { .. })));

    assert!(
        vault
            .0
            .lock()
            .unwrap()
            .as_deref()
            .unwrap()
            .contains(&new.pairing_id)
    );

    assert!(cache_alerts::load(path, &new.pairing_id).unwrap().is_some());

    assert_eq!(
        std::fs::read(dir.path().join("drafts.json")).unwrap(),
        b"b-drafts"
    );

    assert_eq!(
        std::fs::read(dir.path().join("outbox.json")).unwrap(),
        b"b-outbox"
    );

    assert!(!check.wipe_owed());

    assert_eq!(
        app.lock().pairing.as_ref().unwrap().pairing_id,
        new.pairing_id
    );
}

#[tokio::test]
async fn a_401_for_the_current_pairing_still_wipes_it() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(MemVault::default());
    let paired = pairing("https://a.test");
    let (script, _) = stub(None);
    let check = client(dir.path(), &vault, &paired, script);

    save_pairing(&vault, &paired);

    assert!(matches!(
        check.check_attention().await,
        Err(CoreError::Unpaired)
    ));

    assert!(
        vault
            .0
            .lock()
            .unwrap()
            .as_deref()
            .is_none_or(|text| text == "null")
    );

    assert_eq!(check.lock().connection, ConnectionState::Unpaired);
}

#[tokio::test]
async fn two_clients_over_one_folder_take_turns_changing_the_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(MemVault::default());
    let paired = pairing("https://a.test");
    let (first, _) = stub(None);
    let (second, _) = stub(None);
    let one = client(dir.path(), &vault, &paired, first);
    let two = client(dir.path(), &vault, &paired, second);
    let held = one.pairing_lock();

    assert!(two.pairing_lock.try_lock().is_err());
    drop(held);
    assert!(two.pairing_lock.try_lock().is_ok());
}

#[tokio::test]
async fn a_stale_remember_attention_does_not_write_the_old_baseline_over_the_new() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let vault = Arc::new(MemVault::default());
    let (old, new) = (pairing("https://a.test"), pairing("https://b.test"));
    let (script, _) = stub(None);
    let stale = client(dir.path(), &vault, &old, script);

    stale.lock().list_loaded = true;
    save_pairing(&vault, &new);
    cache_alerts::save(path, &new.pairing_id, &["kept".to_owned()].into()).unwrap();

    stale.remember_attention();

    let kept = cache_alerts::load(path, &new.pairing_id).unwrap();

    assert_eq!(kept, Some(["kept".to_owned()].into()));
}
