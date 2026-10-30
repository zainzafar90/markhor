use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::chat::chat_delivery_kit::{ORIGIN, down, rig};
use crate::ffi::ffi_records::ConnectionState;
use crate::session::session_claim_vault::prepare_storage;
use crate::session::session_pairing_kit::{Gate, Overlap, old_pairing, session_with};
use crate::session::session_unpair_tests::{fresh_pairing, with_unsent_data};

#[tokio::test(start_paused = true)]
async fn a_late_401_from_before_a_same_origin_repair_wipes_nothing() {
    let rig = rig(|_, _| down());

    with_unsent_data(&rig).await;

    let old_client = rig.session.lock().epoch;
    let (pairing, http) = fresh_pairing();

    rig.session.adopt(&pairing, http).unwrap();

    assert!(
        !rig.session.unpaired_if(old_client),
        "the late 401 is stale"
    );
    assert_eq!(rig.session.outbox.pending(ORIGIN).unwrap().len(), 1);
    assert!(rig.session.lock().pairing.is_some());
    assert_ne!(rig.session.lock().connection, ConnectionState::Unpaired);
}

#[tokio::test]
async fn a_claim_that_began_before_a_resume_attached_is_stale_and_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Gate::holding(&old_pairing());
    let session = session_with(&vault, &dir, None);
    let claim = Overlap::new();
    let (pairing, http) = fresh_pairing();
    let claimer = session.clone();
    let refused = Arc::new(AtomicBool::new(false));
    let verdict = Arc::clone(&refused);

    *vault.on_load.lock().unwrap() = Some(claim.hook(move || {
        verdict.store(claimer.adopt(&pairing, http).is_err(), Ordering::SeqCst);
    }));

    session.resume();

    assert!(claim.join());
    assert!(refused.load(Ordering::SeqCst), "its epoch was read earlier");
    assert_eq!(vault.token().as_deref(), Some("old"));
    assert_eq!(
        session
            .lock()
            .pairing
            .as_ref()
            .and_then(|each| each.token.clone())
            .as_deref(),
        Some("old"),
        "memory follows the vault"
    );
    assert_eq!(
        session.outbox.admission().ok().map(|(_, id)| id),
        vault.pairing_id(),
        "admission is open for the pairing the vault holds"
    );
}

#[tokio::test]
async fn a_resume_after_a_landed_claim_attaches_the_claimed_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Gate::holding(&old_pairing());
    let session = session_with(&vault, &dir, None);
    let (pairing, http) = fresh_pairing();

    session.adopt(&pairing, http).unwrap();
    session.resume();

    assert_eq!(vault.token().as_deref(), Some("new"));
    assert_eq!(
        session
            .lock()
            .pairing
            .as_ref()
            .and_then(|each| each.token.clone())
            .as_deref(),
        Some("new")
    );
}

#[tokio::test]
async fn a_preflight_cannot_restore_a_pairing_that_ended_after_its_read() {
    let dir = tempfile::tempdir().unwrap();
    let paired = old_pairing();
    let vault = Gate::holding(&paired);
    let session = session_with(&vault, &dir, Some(paired));
    let unpair = Overlap::new();
    let ender = session.clone();

    *vault.on_load.lock().unwrap() = Some(unpair.hook(move || {
        ender.forget().unwrap();
    }));

    session.prepare_vault(vault.as_ref()).unwrap();

    assert!(unpair.join());
    assert_eq!(vault.token(), None, "the ended token stays gone");
}

#[test]
fn a_preflight_whose_generation_moved_does_not_write() {
    let vault = Gate::default();

    prepare_storage(&vault, &|| false).unwrap();

    assert!(
        vault.record.lock().unwrap().is_none(),
        "nothing was written"
    );
}
