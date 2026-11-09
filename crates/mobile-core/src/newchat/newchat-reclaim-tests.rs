use crate::cache::cache_outbox::{Phase, StoredSend};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_intent::CreateFail;
use crate::newchat::newchat_kit::{ORIGIN, Rig, down, exhaust, rig, settle};
use crate::session::session_unpair_tests::fresh_pairing;
use crate::wire::wire_result::Failure;

fn input() -> NewChat {
    NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new()).unwrap()
}

async fn held_intent() -> Rig {
    let rig = rig(|_, _| down());
    let _ = rig.session.create_chat(input()).await;

    exhaust().await;

    rig
}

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

fn refused() -> CreateFail {
    CreateFail::Failed(Failure::Rejected {
        status: 422,
        error: serde_json::from_str(r#"{"environment_id":null,"error":"invalid","message":"no"}"#)
            .unwrap(),
        retry_after_ms: None,
    })
}

fn owned_create(rig: &Rig) -> StoredSend {
    let facts = rig.session.pairing_facts().unwrap();
    let held = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();

    rig.session
        .outbox
        .reclaim_create(&held.id(), facts.generation)
        .unwrap()
        .unwrap()
}

#[tokio::test(start_paused = true)]
async fn a_refusal_from_an_earlier_admission_never_deletes_the_first_message() {
    let rig = held_intent().await;
    let owned = owned_create(&rig);

    rig.session.outbox.open_for(&owned.pairing_id);
    rig.session.settle_failed_create(&owned, &refused());

    let kept = rig.session.outbox.pending(ORIGIN).unwrap();

    assert_eq!(kept.len(), 1, "the intent is still there");
    assert!(!kept[0].in_flight, "and free to be retried");
}

#[tokio::test(start_paused = true)]
async fn a_current_refusal_still_drops_the_intent() {
    let rig = held_intent().await;
    let owned = owned_create(&rig);

    rig.session.settle_failed_create(&owned, &refused());

    assert!(rig.session.outbox.pending(ORIGIN).unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_confirmation_from_an_earlier_admission_changes_nothing() {
    let rig = held_intent().await;
    let owned = owned_create(&rig);

    rig.session.outbox.open_for(&owned.pairing_id);

    assert!(!rig.session.outbox.confirm_create(&owned).unwrap());
    assert!(rig.session.outbox.is_uncreated(&owned.id()));
}

#[tokio::test(start_paused = true)]
async fn a_stale_result_for_a_retried_in_flight_create_wakes_delivery() {
    let rig = held_intent().await;
    let owned = owned_create(&rig);

    rig.session.outbox.hold_all().unwrap();
    assert!(rig.session.outbox.retry(&owned.id()).unwrap());
    rig.session.wake_delivery();
    settle().await;

    let before = rig.creates().len();

    rig.session.settle_failed_create(&owned, &CreateFail::Stale);
    settle().await;

    assert!(rig.creates().len() > before, "the retry was delivered");
}

#[tokio::test(start_paused = true)]
async fn a_create_in_flight_still_counts_as_work_for_a_returning_connection() {
    let rig = held_intent().await;
    let facts = rig.session.pairing_facts().unwrap();
    let held = rig.session.outbox.pending(ORIGIN).unwrap()[0].clone();

    rig.session
        .outbox
        .reclaim_create(&held.id(), facts.generation)
        .unwrap()
        .unwrap();

    let chats = rig.session.outbox.chats_with_work(|_| true);

    assert_eq!(chats, vec![held.conversation_id]);
}
