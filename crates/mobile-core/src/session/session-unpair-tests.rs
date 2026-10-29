use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, Rig, command, down, exhaust, rig};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::pair::pair_record::Pairing;
use crate::wire::wire_http::{HttpTransport, build_client};

pub(crate) fn fresh_pairing() -> (Pairing, HttpTransport) {
    pairing_at(ORIGIN)
}

pub(crate) fn pairing_at(origin: &str) -> (Pairing, HttpTransport) {
    let pairing = Pairing::new(origin.into(), Some("new".into()));
    let http = HttpTransport::new(
        build_client("t").unwrap(),
        pairing.origin.clone(),
        "new".into(),
    );

    (pairing, http)
}

pub(crate) async fn with_unsent_data(rig: &Rig) {
    rig.ctx
        .queue_pending(command("old pairing's text"))
        .unwrap();
    exhaust().await;
    rig.ctx.set_draft("old draft").unwrap();
}

fn block(rig: &Rig, file: &str) {
    std::fs::create_dir(rig.dir.path().join(file)).unwrap();
}

fn unblock(rig: &Rig, file: &str) {
    std::fs::remove_dir(rig.dir.path().join(file)).unwrap();
}

#[tokio::test(start_paused = true)]
async fn a_claim_over_a_live_pairing_to_another_origin_wipes_the_old_data_first() {
    let rig = rig(|_, _| down());

    with_unsent_data(&rig).await;
    assert_eq!(rig.session.outbox.pending(ORIGIN).unwrap().len(), 1);

    let (pairing, http) = pairing_at("https://other.test");
    let before = rig
        .session
        .lock()
        .pairing
        .as_ref()
        .unwrap()
        .pairing_id
        .clone();

    rig.session.adopt(&pairing, http).unwrap();

    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
    assert_eq!(rig.session.drafts.get(CHAT), "");
    assert_ne!(
        rig.session.lock().pairing.as_ref().unwrap().pairing_id,
        before
    );
    assert!(matches!(
        rig.ctx.set_draft("late"),
        Err(CoreError::Unpaired)
    ));
}

#[tokio::test(start_paused = true)]
async fn a_claim_whose_wipe_fails_fails_and_keeps_the_old_pairing() {
    let rig = rig(|_, _| down());

    with_unsent_data(&rig).await;
    block(&rig, "outbox.json.tmp");

    let (pairing, http) = fresh_pairing();
    let old = rig
        .session
        .lock()
        .pairing
        .as_ref()
        .unwrap()
        .pairing_id
        .clone();
    let failed = rig.session.adopt(&pairing, http).unwrap_err();

    assert!(failed.to_string().contains("previous pairing"));
    assert_eq!(rig.session.lock().pairing.as_ref().unwrap().pairing_id, old);
}

#[tokio::test(start_paused = true)]
async fn an_explicit_unpair_that_cannot_record_the_owed_wipe_keeps_the_pairing() {
    let rig = rig(|_, _| down());

    block(&rig, "wipe-owed.json");

    let result = rig.session.forget();

    assert!(result.is_err());
    assert!(rig.session.lock().pairing.is_some(), "still paired");
    assert_eq!(rig.session.lock().connection, ConnectionState::Connected);
}

#[tokio::test(start_paused = true)]
async fn a_401_still_drops_the_token_and_a_later_claim_cannot_adopt_old_data() {
    let rig = rig(|_, _| down());

    with_unsent_data(&rig).await;
    block(&rig, "wipe-owed.json");
    block(&rig, "outbox.json.tmp");

    let epoch = rig.session.lock().epoch;

    assert!(rig.session.unpaired_if(epoch));
    assert!(rig.session.lock().pairing.is_none(), "the token is gone");
    assert!(rig.session.wipe_owed(), "the wipe is still owed, in memory");

    let (pairing, http) = fresh_pairing();

    assert!(rig.session.adopt(&pairing, http).is_err());

    unblock(&rig, "wipe-owed.json");
    unblock(&rig, "outbox.json.tmp");

    let (pairing, http) = fresh_pairing();

    rig.session.adopt(&pairing, http).unwrap();

    assert!(!rig.session.wipe_owed());
}
