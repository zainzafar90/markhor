use super::cache_outbox::{OutboxStore, Phase};

const ORIGIN: &str = "https://a.test";
const COMMAND: &str = r#"{"command_id":"01920000-0000-7000-8000-000000000001","kind":"queue_next","text":"hi","settings":{"model":null}}"#;

fn store_with(file: &str) -> (tempfile::TempDir, OutboxStore) {
    let dir = tempfile::tempdir().unwrap();

    std::fs::write(dir.path().join("outbox.json"), file).unwrap();

    let store = OutboxStore::new(dir.path().to_str().unwrap().into());

    (dir, store)
}

fn phases(store: &OutboxStore) -> Vec<Phase> {
    store
        .pending(ORIGIN)
        .unwrap()
        .iter()
        .map(|each| each.phase)
        .collect()
}

#[test]
fn a_round_2_record_loads_held_and_is_never_delivered() {
    /* the round 2 shape: disposition and replaced_by, no format, no phase */
    let round_2 = format!(
        r#"[{{"origin":"{ORIGIN}","conversation_id":"c1","command":{COMMAND},
              "disposition":"deliver","replaced_by":null}}]"#
    );
    let (_dir, store) = store_with(&round_2);

    assert_eq!(phases(&store), vec![Phase::Held]);
    assert!(store.next_deliver(|_| true).is_none());
}

#[test]
fn a_record_without_the_current_format_is_held_even_if_it_says_deliver() {
    let round_3 = format!(
        r#"[{{"origin":"{ORIGIN}","conversation_id":"c1","command":{COMMAND},"phase":"deliver","attempt":4}}]"#
    );
    let (_dir, store) = store_with(&round_3);

    assert_eq!(phases(&store), vec![Phase::Held]);
    assert!(store.next_deliver(|_| true).is_none());
}

#[test]
fn a_current_record_keeps_its_phase() {
    let current = format!(
        r#"[{{"origin":"{ORIGIN}","pairing_id":"p1","format":3,"conversation_id":"c1","command":{COMMAND},"phase":"deliver"}}]"#
    );
    let (_dir, store) = store_with(&current);

    assert_eq!(phases(&store), vec![Phase::Deliver]);
}

#[test]
fn a_replaced_record_keeps_its_id_and_its_row_is_the_servers() {
    let replaced = "01920000-0000-7000-8000-0000000000aa";
    let round_2 = format!(
        r#"[{{"origin":"{ORIGIN}","conversation_id":"c1","command":{COMMAND},
              "disposition":"cancelled_unknown","replaced_by":"{replaced}"}}]"#
    );
    let (_dir, store) = store_with(&round_2);
    let kept = store.pending(ORIGIN).unwrap();

    assert_eq!(kept[0].replaced_by.unwrap().to_string(), replaced);
    assert!(store.shown(ORIGIN, "p1").unwrap().is_empty());
}

#[test]
fn only_this_pairings_records_and_older_held_ones_are_shown() {
    let record = |pairing: &str| {
        format!(
            r#"{{"origin":"{ORIGIN}","pairing_id":"{pairing}","format":3,"conversation_id":"c1","command":{COMMAND},"phase":"held"}}"#
        )
    };
    let (_dir, mine) = store_with(&format!("[{}]", record("p1")));
    let (_other, theirs) = store_with(&format!("[{}]", record("p2")));

    assert_eq!(mine.shown(ORIGIN, "p1").unwrap().len(), 1);
    assert!(theirs.shown(ORIGIN, "p1").unwrap().is_empty());
}
