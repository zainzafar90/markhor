use markhor_contract::event::EventEnvelope;
use serde_json::{Value, json};

use super::*;
use crate::chat::chat_demo_settings::unknown_settings;
use crate::chat::chat_state::Live;
use crate::ffi::ffi_records_composer::SendMode;

const ENV: &str = "01920000-0000-7000-8000-000000000001";
const CHAT: &str = "01920000-0000-7000-8000-0000000000c1";
const RUN_A: &str = "01920000-0000-7000-8000-0000000000a1";
const RUN_B: &str = "01920000-0000-7000-8000-0000000000a2";
const BURST: &str = "01920000-0000-7000-8000-00000000b0b1";
const CMD: &str = "01920000-0000-7000-8000-0000000000b1";

fn fresh() -> ChatState {
    ChatState {
        rows: Default::default(),
        older: Vec::new(),
        running: false,
        run_id: None,
        stopping: false,
        compacting: None,
        turn_text: Some(String::new()),
        context: None,
        queued: Vec::new(),
        failed: Vec::new(),
        settings: unknown_settings(),
        preferred: SendMode::Queue,
        live: Live::default(),
    }
}

fn env(seq: u64, run: &str, command: Option<&str>, kind: &str, data: Value) -> EventEnvelope {
    serde_json::from_value(json!({
        "environment_id": ENV, "journal_generation": 1, "seq": seq,
        "conversation_id": CHAT, "run_id": run, "command_id": command,
        "at": "2026-11-14T10:00:00Z", "type": kind, "data": data,
    }))
    .unwrap()
}

fn started(seq: u64, run: &str) -> EventEnvelope {
    let data = json!({"native_session_id": "s1", "model": "m"});

    env(seq, run, Some(CMD), "run.started", data)
}

fn ended(seq: u64, run: &str) -> EventEnvelope {
    let data = json!({"status": "completed", "error": null});

    env(seq, run, Some(CMD), "run.ended", data)
}

fn burst_call(seq: u64) -> EventEnvelope {
    let data =
        json!({"tool_id": "t1", "name": "Read", "input_preview": "{}", "input_blob_id": null});

    env(seq, BURST, None, "run.tool_call", data)
}

fn burst_result(seq: u64) -> EventEnvelope {
    let data = json!({"tool_id": "t1", "is_error": false, "output_preview": "ok", "blob_id": null});

    env(seq, BURST, None, "run.tool_result", data)
}

fn play(events: &[EventEnvelope]) -> ChatState {
    let mut state = fresh();

    events.iter().for_each(|each| {
        apply(&mut state, each);
    });

    state
}

#[test]
fn a_finished_turn_leaves_the_chat_idle() {
    let state = play(&[started(1, RUN_A), ended(2, RUN_A)]);

    assert!(!state.running);
    assert_eq!(state.run_id, None);
}

#[test]
fn a_burst_never_changes_running() {
    let during = play(&[started(1, RUN_A), burst_call(2), burst_result(3)]);
    let after = play(&[
        started(1, RUN_A),
        ended(2, RUN_A),
        burst_call(3),
        burst_result(4),
    ]);

    assert!(during.running);
    assert!(!after.running);
}

#[test]
fn a_burst_inside_a_turn_does_not_swallow_the_turn_end() {
    let state = play(&[
        started(1, RUN_A),
        burst_call(2),
        ended(3, RUN_A),
        burst_result(4),
    ]);

    assert!(!state.running);
}

#[test]
fn a_turn_end_naming_another_run_still_ends_the_turn() {
    /* one run per chat; any end idles */
    let state = play(&[started(1, RUN_A), ended(2, RUN_B)]);

    assert!(!state.running);
    assert_eq!(state.run_id, None);
}

#[test]
fn the_run_a_page_restored_ends_when_its_end_arrives() {
    let mut state = fresh();

    state.running = true;
    state.run_id = Some(RUN_A.to_owned());
    apply(&mut state, &ended(5, RUN_A));

    assert!(!state.running);
}
