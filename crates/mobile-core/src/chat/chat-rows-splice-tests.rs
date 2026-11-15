use super::*;

fn note(text: &str) -> RowBody {
    RowBody::Notice { text: text.into() }
}

fn store(keys: &[&str]) -> RowStore {
    let mut store = RowStore::default();

    keys.iter().for_each(|key| store.push(key, note("x")));

    store
}

fn wanted(keys: &[&str]) -> Vec<(String, RowBody)> {
    keys.iter()
        .map(|key| ((*key).to_owned(), note("x")))
        .collect()
}

#[test]
fn a_tail_that_only_grows_reports_one_insert() {
    let mut rows = store(&["a", "b"]);
    let seen = rows.revision();

    rows.replace_from(1, wanted(&["b", "c"]));

    let delta = rows.delta_since(seen);

    assert_eq!(delta.inserted.len(), 1);
    assert_eq!(delta.inserted[0].key, "c");
    assert!(delta.updated.is_empty() && delta.removed.is_empty());
}

#[test]
fn a_changed_body_is_an_update_and_a_vanished_row_a_removal() {
    let mut rows = store(&["a", "b", "c"]);
    let seen = rows.revision();
    let mut next = wanted(&["b"]);

    next[0].1 = note("changed");
    rows.replace_from(1, next);

    let delta = rows.delta_since(seen);

    assert_eq!(delta.updated, ["b"]);
    assert_eq!(delta.removed, ["c"]);
    assert_eq!(rows.keys(), ["a", "b"]);
}

#[test]
fn a_row_that_moves_is_removed_and_inserted_at_its_new_place() {
    let mut rows = store(&["a", "b", "c"]);
    let seen = rows.revision();

    rows.replace_from(0, wanted(&["a", "c", "b"]));

    let delta = rows.delta_since(seen);

    assert_eq!(rows.keys(), ["a", "c", "b"]);
    assert!(delta.removed.contains(&"c".to_owned()) || delta.removed.contains(&"b".to_owned()));
    assert_eq!(rows.position("b"), Some(2));
}

#[test]
fn replacing_an_empty_tail_appends() {
    let mut rows = store(&["a"]);

    rows.replace_from(1, wanted(&["b", "c"]));

    assert_eq!(rows.keys(), ["a", "b", "c"]);
    assert_eq!(rows.len(), 3);
}

mod streaming_cost {
    use markhor_contract::event::EventEnvelope;
    use serde_json::json;

    use super::RowStore;
    use crate::chat::chat_heap_tests::allocated;
    use crate::chat::chat_live::reproject;
    use crate::chat::chat_live_apply::apply;
    use crate::chat::chat_state::{ChatState, Live};
    use crate::ffi::ffi_records_composer::SendMode;

    pub fn state() -> ChatState {
        ChatState {
            rows: RowStore::default(),
            older: Vec::new(),
            running: true,
            run_id: None,
            stopping: false,
            compacting: None,
            turn_text: Some(String::new()),
            context: None,
            queued: Vec::new(),
            failed: Vec::new(),
            settings: crate::chat::chat_demo_settings::unknown_settings(),
            preferred: SendMode::Queue,
            live: Live::default(),
        }
    }

    pub fn token(seq: u64, text: &str) -> EventEnvelope {
        serde_json::from_value(json!({
            "environment_id": "01920000-0000-7000-8000-000000000001",
            "journal_generation": 1, "seq": seq,
            "conversation_id": "01920000-0000-7000-8000-0000000000c1",
            "run_id": "01920000-0000-7000-8000-0000000000a1", "command_id": null,
            "at": "2026-10-29T10:00:00Z", "type": "run.text",
            "data": {"block_id": "txt:a", "text": text},
        }))
        .unwrap()
    }

    #[test]
    fn a_tail_update_allocates_the_token_not_the_message() {
        let mut state = state();
        let message = "x".repeat(400_000);

        apply(&mut state, &token(1, &message));

        let (before, _) = allocated();

        for seq in 2..22 {
            apply(&mut state, &token(seq, " more"));
        }

        let (after, _) = allocated();

        assert!(
            after - before < message.len() * 3,
            "{} bytes",
            after - before
        );
    }

    fn calls_per_token(paragraphs: usize) -> usize {
        let mut state = state();
        let mut low = apply(&mut state, &token(1, &"para\n\n".repeat(paragraphs)));

        reproject("chat", &mut state, low);

        let (_, before) = allocated();

        for seq in 2..12 {
            low = apply(&mut state, &token(seq, " word"));
            reproject("chat", &mut state, low);
        }

        let (_, after) = allocated();

        (after - before) / 10
    }

    #[test]
    fn a_long_reply_does_not_clone_its_settled_blocks_per_token() {
        let short = calls_per_token(50);
        let long = calls_per_token(2_000);

        assert!(long < short * 2, "short {short}, long {long}");
    }
}
