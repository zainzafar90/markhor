use super::tests::send;
use super::*;

#[test]
fn past_the_cap_a_new_send_is_refused_and_nothing_is_evicted() {
    let store = OutboxStore::new(String::new());
    let first = send("first");

    store.add(first.clone(), 0).unwrap();

    for n in 1..MAX_UNACKED {
        store.add(send(&format!("m{n}")), 0).unwrap();
    }

    assert!(matches!(
        store.add(send("one too many"), 0),
        Err(CoreError::Invalid { .. })
    ));

    let kept = store.pending("https://a.test").unwrap();

    assert_eq!(kept.len(), MAX_UNACKED);
    assert_eq!(kept[0].id(), first.id());
}

#[test]
fn the_same_id_is_added_once() {
    let store = OutboxStore::new(String::new());
    let item = send("once");

    assert!(store.add(item.clone(), 0).unwrap());
    assert!(!store.add(item, 0).unwrap());
    assert_eq!(store.pending("https://a.test").unwrap().len(), 1);
}

#[test]
fn a_stale_token_cannot_delete_or_hold_a_record() {
    let store = OutboxStore::new(String::new());
    let item = send("token");
    let id = item.id();

    store.add(item, 0).unwrap();

    let first = store.pending("https://a.test").unwrap().remove(0);

    assert!(store.hold(&id, Some(first.attempt)).unwrap());
    assert!(store.retry(&id).unwrap());
    assert!(!store.hold(&id, Some(first.attempt)).unwrap());
    assert!(!store.remove_if(&id, Phase::Deliver, first.attempt).unwrap());
    assert_eq!(store.pending("https://a.test").unwrap().len(), 1);
}

#[test]
fn stop_wins_over_a_later_admission() {
    let store = OutboxStore::new(String::new());
    let item = send("stop");
    let id = item.id();

    store.add(item, 0).unwrap();

    let queued = store.pending("https://a.test").unwrap().remove(0);

    assert!(store.hold(&id, None).unwrap());
    assert!(store.admit(&id, queued.attempt, |_| true).is_none());
    assert!(store.next_deliver(|_| true).is_none());
}

#[test]
fn a_held_record_cannot_be_discarded_while_a_request_is_out() {
    let store = OutboxStore::new(String::new());
    let item = send("busy");
    let id = item.id();

    store.add(item, 0).unwrap();

    let queued = store.pending("https://a.test").unwrap().remove(0);

    store.admit(&id, queued.attempt, |_| true).unwrap();
    store.hold(&id, None).unwrap();
    assert!(store.begin_discard(&id).is_err());
    store.end_attempt(&id);
    assert_eq!(store.begin_discard(&id).unwrap(), queued.attempt);
}
