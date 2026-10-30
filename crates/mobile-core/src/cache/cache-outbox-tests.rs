use super::*;
use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::ids::CommandId;

fn send(text: &str) -> StoredSend {
    StoredSend::new(
        "https://a.test".into(),
        "p1".into(),
        "c1".into(),
        SubmitCommand {
            command_id: CommandId::new_v7(),
            kind: CommandKind::QueueNext,
            text: text.into(),
            settings: CommandSettings::default(),
            expected_run_id: None,
            expected_environment_id: None,
            attachments: Vec::new(),
            images_as_files: false,
            retry_of: None,
        },
        Vec::new(),
    )
}

#[test]
fn a_saved_send_survives_a_restart_with_the_same_command_id() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap().to_owned();
    let item = send("hello");

    OutboxStore::new(path.clone()).add(item.clone(), 0).unwrap();

    let again = OutboxStore::new(path).pending("https://a.test").unwrap();

    assert_eq!(again.len(), 1);
    assert_eq!(again[0].command, item.command);
    assert_eq!(again[0].phase, Phase::Deliver);
}

#[test]
fn removal_other_origins_and_wipe() {
    let dir = tempfile::tempdir().unwrap();
    let store = OutboxStore::new(dir.path().to_str().unwrap().to_owned());
    let (first, second) = (send("a"), send("b"));

    store.add(first.clone(), 0).unwrap();
    store.add(second, 0).unwrap();
    take(&store, &first);
    assert_eq!(store.pending("https://a.test").unwrap().len(), 1);
    assert!(store.pending("https://other.test").unwrap().is_empty());
    store.wipe().unwrap();
    assert!(store.pending("https://a.test").unwrap().is_empty());
    assert!(matches!(
        store.add(send("late"), 0),
        Err(CoreError::Unpaired)
    ));
    assert!(!dir.path().join(FILE).exists());
}

#[test]
fn a_corrupt_outbox_is_an_error_not_an_empty_list() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::write(dir.path().join(FILE), "[broken").unwrap();

    let store = OutboxStore::new(dir.path().to_str().unwrap().to_owned());

    assert!(store.pending("https://a.test").is_err());
    assert!(dir.path().join(FILE).exists());
}

/* a directory named like the temp file makes every write fail */
fn break_writes(dir: &std::path::Path) {
    std::fs::create_dir(dir.join(format!("{FILE}.tmp"))).unwrap();
}

#[test]
fn a_failed_write_leaves_no_ghost_send_in_memory() {
    let dir = tempfile::tempdir().unwrap();
    let store = OutboxStore::new(dir.path().to_str().unwrap().to_owned());

    break_writes(dir.path());

    assert!(store.add(send("lost"), 0).is_err());
    assert!(store.pending("https://a.test").unwrap().is_empty());
}

#[test]
fn a_failed_removal_keeps_the_send_so_a_retry_cannot_lose_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = OutboxStore::new(dir.path().to_str().unwrap().to_owned());
    let item = send("keep");

    store.add(item.clone(), 0).unwrap();
    break_writes(dir.path());

    let stored = store.pending("https://a.test").unwrap().remove(0);

    assert!(
        store
            .remove_if(&stored.id(), Phase::Deliver, stored.attempt)
            .is_err()
    );
    assert_eq!(store.pending("https://a.test").unwrap(), vec![stored]);
}

fn take(store: &OutboxStore, item: &StoredSend) {
    let stored = store
        .pending(&item.origin)
        .unwrap()
        .into_iter()
        .find(|each| each.id() == item.id())
        .unwrap();

    assert!(
        store
            .remove_if(&stored.id(), Phase::Deliver, stored.attempt)
            .unwrap()
    );
}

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
