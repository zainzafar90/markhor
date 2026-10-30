use crate::cache::cache_outbox::Phase;
use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, command, down, exhaust, rig};
use crate::ffi::ffi_error::CoreError;
use crate::session::session_unpair_tests::{fresh_pairing, with_unsent_data};

#[tokio::test(start_paused = true)]
async fn a_same_origin_repair_keeps_unsent_text_held_under_the_new_pairing() {
    let rig = rig(|_, _| down());

    with_unsent_data(&rig).await;

    let (pairing, http) = fresh_pairing();
    let kept_id = rig
        .session
        .lock()
        .pairing
        .as_ref()
        .unwrap()
        .pairing_id
        .clone();

    rig.session.adopt(&pairing, http).unwrap();
    exhaust().await;

    let kept = rig.session.outbox.pending(ORIGIN).unwrap();

    assert_eq!(kept.len(), 1, "the text survived the re-pair");
    assert_eq!(kept[0].phase, Phase::Held, "and waits for the user");
    assert_eq!(
        kept[0].pairing_id, kept_id,
        "the send keeps the id it was written under"
    );
    assert_eq!(
        rig.session.lock().pairing.as_ref().unwrap().pairing_id,
        kept_id
    );
    assert_eq!(rig.session.outbox.shown(ORIGIN, &kept_id).unwrap().len(), 1);
    assert_eq!(rig.session.drafts.get(CHAT), "", "drafts still go");
}

#[tokio::test(start_paused = true)]
async fn a_send_admitted_before_the_claim_is_visible_after_it_or_refused() {
    let rig = rig(|_, _| down());
    let (late, generation) = rig.ctx.stored(command("late")).unwrap();
    let (pairing, http) = fresh_pairing();

    rig.session.adopt(&pairing, http).unwrap();

    let saved = rig.session.outbox.add(late, generation);

    assert!(matches!(saved, Err(CoreError::Unpaired)), "{saved:?}");
}
