use crate::chat::chat_delivery_kit::{ORIGIN, down, rig};
use crate::ffi::ffi_records::ConnectionState;
use crate::session::session_claim_vault::prepare_storage;
use crate::session::session_pairing_kit::{Gate, Overlap, old_pairing, session_with};
use crate::session::session_unpair_tests::{fresh_pairing, with_unsent_data};

/* finding 1: a 401 wipes only when its generation is current */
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

/* finding 2: the claim lands while a resume has read the old pairing */
#[tokio::test]
async fn a_resume_that_read_the_old_pairing_cannot_overwrite_a_claim_that_landed() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Gate::holding(&old_pairing());
    let session = session_with(&vault, &dir, None);
    let claim = Overlap::new();
    let (pairing, http) = fresh_pairing();
    let claimer = session.clone();

    *vault.on_load.lock().unwrap() = Some(claim.hook(move || {
        claimer.adopt(&pairing, http).unwrap();
    }));

    session.resume();

    assert!(claim.join());
    assert_eq!(vault.token().as_deref(), Some("new"));
    assert_eq!(
        session
            .lock()
            .pairing
            .as_ref()
            .and_then(|each| each.token.clone())
            .as_deref(),
        Some("new"),
        "memory follows the vault"
    );
    assert_eq!(
        session.outbox.admission().ok().map(|(_, id)| id),
        vault.pairing_id(),
        "admission is open for the pairing the vault holds"
    );
}

/* finding 5: an unpair lands between the preflight's read and its save */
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

/* a stale generation does nothing: the preflight skips its save */
#[test]
fn a_preflight_whose_generation_moved_does_not_write() {
    let vault = Gate::default();

    prepare_storage(&vault, &|| false).unwrap();

    assert!(
        vault.record.lock().unwrap().is_none(),
        "nothing was written"
    );
}
