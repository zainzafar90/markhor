use super::cache_outbox::{OutboxStore, Phase, StoredSend};
use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::ids::CommandId;

const ORIGIN: &str = "https://a.test";

fn send(text: &str) -> StoredSend {
    StoredSend::new(
        ORIGIN.into(),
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
            skip_idle_compaction: false,
            retry_of: None,
        },
        Vec::new(),
    )
}

fn held_store(dir: &tempfile::TempDir) -> (OutboxStore, String) {
    let store = OutboxStore::new(dir.path().to_str().unwrap().into());
    let item = send("held");
    let id = item.id();

    store.open_for("p1");
    store.add(item, store.generation()).unwrap();
    assert!(store.hold(&id, None).unwrap());

    (store, id)
}

#[test]
fn a_record_being_discarded_refuses_retry_until_the_discard_ends() {
    let dir = tempfile::tempdir().unwrap();
    let (store, id) = held_store(&dir);
    let token = store.begin_discard(&id).unwrap();

    assert!(store.retry(&id).is_err(), "retry waits for the discard");
    assert!(store.begin_discard(&id).is_err(), "one discard at a time");
    assert_eq!(store.pending(ORIGIN).unwrap()[0].phase, Phase::Held);
    assert_eq!(store.pending(ORIGIN).unwrap()[0].attempt, token);

    store.end_discard(&id);

    assert!(store.retry(&id).unwrap());
    assert_eq!(store.pending(ORIGIN).unwrap()[0].phase, Phase::Deliver);
}

#[test]
fn tokens_after_a_restart_start_above_every_saved_one() {
    let dir = tempfile::tempdir().unwrap();
    let (first, _) = held_store(&dir);

    for _ in 0..3 {
        first.add(send("more"), first.generation()).unwrap();
    }

    let saved_top = first
        .pending(ORIGIN)
        .unwrap()
        .iter()
        .map(|each| each.attempt)
        .max()
        .unwrap();
    let restarted = OutboxStore::new(dir.path().to_str().unwrap().into());

    restarted.open_for("p1");
    restarted
        .add(send("after"), restarted.generation())
        .unwrap();

    let newest = restarted
        .pending(ORIGIN)
        .unwrap()
        .into_iter()
        .find(|each| each.command.text == "after")
        .unwrap();

    assert!(
        newest.attempt > saved_top,
        "{} <= {saved_top}",
        newest.attempt
    );
}
