use crate::cache::cache_outbox::Phase;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_intent::CreateFail;
use crate::newchat::newchat_kit::{ORIGIN, Rig, down, exhaust, rig};
use crate::session::session_unpair_tests::fresh_pairing;

fn input() -> NewChat {
    NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new()).unwrap()
}

/* an unconfirmed create left Held, as a relaunch finds it */
async fn held_intent() -> Rig {
    let rig = rig(|_, _| down());
    let _ = rig.session.create_chat(input()).await;

    exhaust().await;

    rig
}

/* finding 3: the claim finishes after `add` found the held intent and before it is reclaimed */
#[tokio::test(start_paused = true)]
async fn a_claim_between_add_and_reclaim_leaves_the_held_intent_alone() {
    let rig = held_intent().await;
    let facts = rig.session.pairing_facts().unwrap();
    let held = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();
    let (pairing, http) = fresh_pairing();

    rig.session.adopt(&pairing, http).unwrap();

    let reclaimed = rig
        .session
        .outbox
        .reclaim_create(&held.id(), facts.generation);
    let kept = rig.session.outbox.pending(ORIGIN).unwrap();

    assert!(
        matches!(reclaimed, Err(CoreError::Unpaired)),
        "{reclaimed:?}"
    );
    assert_eq!(kept.len(), 1);
    assert_eq!((kept[0].phase, kept[0].in_flight), (Phase::Held, false));
    assert_eq!(kept[0].attempt, held.attempt, "no new token was minted");
}

/* the same race, whole: the stale create must not delete what the claim kept */
#[tokio::test(start_paused = true)]
async fn a_stale_create_never_deletes_the_intent_it_raced() {
    let rig = held_intent().await;
    let facts = rig.session.pairing_facts().unwrap();
    let held = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();
    let owned = rig
        .session
        .outbox
        .reclaim_create(&held.id(), facts.generation)
        .unwrap()
        .unwrap();

    rig.session.settle_failed_create(&owned, &CreateFail::Stale);

    let kept = rig.session.outbox.pending(ORIGIN).unwrap();

    assert_eq!(
        kept.len(),
        1,
        "a stale answer says nothing about the intent"
    );
    assert!(!kept[0].in_flight, "and the intent is free to be retried");
}
