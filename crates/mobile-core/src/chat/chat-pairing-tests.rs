use crate::cache::cache_outbox::{Phase, StoredSend};
use crate::chat::chat_delivery_kit::{CHAT, ORIGIN, accepted, command, exhaust, rig};
use crate::chat::chat_open::open;
use crate::ffi::ffi_records_composer::SendResolution;

fn record_of(pairing_id: &str, text: &str) -> StoredSend {
    StoredSend::new(
        ORIGIN.into(),
        pairing_id.into(),
        CHAT.into(),
        command(text),
        Vec::new(),
    )
}

#[tokio::test(start_paused = true)]
async fn a_record_from_another_pairing_is_never_delivered_or_shown() {
    let rig = rig(|_, _| accepted());
    let old = record_of("another-pairing", "old secrets");
    let id = old.id();
    let generation = rig.session.outbox.generation();

    rig.session.outbox.add(old, generation).unwrap();
    rig.session.wake_delivery();
    exhaust().await;

    assert_eq!(rig.posts(), 0, "same origin, different pairing: not sent");
    assert!(
        rig.session
            .outbox
            .pending(ORIGIN)
            .unwrap()
            .iter()
            .any(|each| each.id() == id && each.phase == Phase::Deliver),
        "the record is neither sent nor dropped"
    );

    let reopened = open(rig.session.clone(), CHAT).unwrap();

    assert!(
        reopened.lock().live.pending.is_empty(),
        "and no row shows it"
    );
}

#[tokio::test(start_paused = true)]
async fn a_record_of_the_current_pairing_is_delivered() {
    let rig = rig(|_, _| accepted());
    let pairing_id = rig
        .session
        .lock()
        .pairing
        .as_ref()
        .unwrap()
        .pairing_id
        .clone();
    let mine = record_of(&pairing_id, "mine");
    let generation = rig.session.outbox.generation();

    rig.session.outbox.add(mine, generation).unwrap();
    rig.session.wake_delivery();
    exhaust().await;

    assert_eq!(rig.posts(), 1);
}

#[tokio::test(start_paused = true)]
async fn retrying_a_record_from_before_pairing_ids_adopts_the_current_pairing() {
    let rig = rig(|_, _| accepted());
    let mut legacy = record_of("", "from an older build");
    let id = legacy.id();

    legacy.phase = Phase::Held;

    let generation = rig.session.outbox.generation();

    rig.session.outbox.add(legacy, generation).unwrap();
    open(rig.session.clone(), CHAT)
        .unwrap()
        .resolve_real(&id, SendResolution::Retry)
        .await
        .unwrap();
    exhaust().await;

    assert_eq!(rig.posts(), 1, "the user's retry sent it once");
}
