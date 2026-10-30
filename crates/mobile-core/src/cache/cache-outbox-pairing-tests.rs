use super::cache_outbox::{OutboxStore, Phase};
use crate::ffi::ffi_error::CoreError;

const ORIGIN: &str = "https://a.test";
const COMMAND: &str = r#"{"command_id":"01920000-0000-7000-8000-000000000001","kind":"queue_next","text":"hi","settings":{"model":null}}"#;

fn record(pairing: &str) -> String {
    format!(
        r#"{{"origin":"{ORIGIN}","pairing_id":"{pairing}","conversation_id":"c1","command":{COMMAND},"phase":"held"}}"#
    )
}

fn store_with(file: &str) -> (tempfile::TempDir, OutboxStore) {
    let dir = tempfile::tempdir().unwrap();

    std::fs::write(dir.path().join("outbox.json"), file).unwrap();

    let store = OutboxStore::new(dir.path().to_str().unwrap().into());

    (dir, store)
}

#[test]
fn a_record_keeps_its_phase_across_a_relaunch() {
    let saved = record("p1").replace("held", "deliver");
    let (_dir, store) = store_with(&format!("[{saved}]"));
    let kept = store.pending(ORIGIN).unwrap();

    assert_eq!(kept[0].phase, Phase::Deliver);
}

#[test]
fn only_this_pairings_records_are_shown() {
    let (_dir, mine) = store_with(&format!("[{}]", record("p1")));
    let (_other, theirs) = store_with(&format!("[{}]", record("p2")));

    assert_eq!(mine.shown(ORIGIN, "p1").unwrap().len(), 1);
    assert!(theirs.shown(ORIGIN, "p1").unwrap().is_empty());
}

#[test]
fn a_record_without_a_pairing_id_is_not_readable() {
    let bare = format!(
        r#"[{{"origin":"{ORIGIN}","conversation_id":"c1","command":{COMMAND},"phase":"held"}}]"#
    );
    let (_dir, store) = store_with(&bare);

    assert!(store.pending(ORIGIN).is_err());
}

#[test]
fn no_send_is_admitted_while_the_outbox_is_closed() {
    let store = OutboxStore::new(String::new());

    assert!(matches!(store.admission(), Err(CoreError::Unpaired)));

    store.open_for("p1");

    let (generation, pairing) = store.admission().unwrap();

    assert_eq!(pairing, "p1");

    store.close();

    assert!(matches!(store.admission(), Err(CoreError::Unpaired)));
    assert_ne!(
        store.generation(),
        generation,
        "an admission read earlier is stale"
    );
}
