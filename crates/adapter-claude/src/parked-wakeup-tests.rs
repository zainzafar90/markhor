use super::{EARLY_FIRE_MS, now_ms, track_wakeup};
use crate::agent_process::Carry;
use crate::parked_observe::observe_parked;
use crate::wire::{Frame, parse_frame};

/* hand-written from T3's reading; no live capture yet */
const FRAMES: &str = include_str!("../tests/fixtures/derived/schedule-wakeup.jsonl");
const FAR_FUTURE_MS: u64 = 4_102_444_800_000;

fn feed(carry: &mut Carry, line: &str, now: u64) {
    let frame = parse_frame(line).unwrap();
    let blocks = match &frame {
        Frame::Assistant(message) | Frame::User(message) => message.message.blocks(),
        _ => Vec::new(),
    };

    track_wakeup(carry, &frame, &blocks, now);
}

fn line(index: usize) -> &'static str {
    FRAMES.lines().nth(index).unwrap()
}

#[test]
fn a_schedule_call_and_its_result_set_the_due_time() {
    let mut carry = Carry::default();

    feed(&mut carry, line(0), 1);
    assert_eq!(carry.wakeup_calls, ["toolu_wake_1"]);
    assert_eq!(carry.wakeup_due, None);

    feed(&mut carry, line(1), 1);
    assert_eq!(carry.wakeup_due, Some(FAR_FUTURE_MS));
    assert!(carry.wakeup_calls.is_empty());
}

#[test]
fn a_stop_result_with_zero_clears_the_pending_wakeup() {
    let mut carry = Carry::default();

    for index in 0..4 {
        feed(&mut carry, line(index), 1);
    }

    assert_eq!(carry.wakeup_due, None);
}

#[test]
fn a_result_without_a_schedule_call_is_ignored() {
    let mut carry = Carry::default();

    feed(&mut carry, line(1), 1);

    assert_eq!(carry.wakeup_due, None);
}

#[test]
fn a_failed_call_without_a_time_clears_the_pending_wakeup() {
    let mut carry = Carry {
        wakeup_due: Some(FAR_FUTURE_MS),
        ..Carry::default()
    };
    let failed = r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"toolu_wake_1","is_error":true,"content":"no"}]}}"#;

    feed(&mut carry, line(0), 1);
    feed(&mut carry, failed, 1);

    assert_eq!(carry.wakeup_due, None);
}

#[test]
fn a_turn_start_near_the_due_time_clears_it_and_an_early_one_keeps_it() {
    let init = r#"{"type":"system","subtype":"init"}"#;
    let due = 1_000_000_u64;
    let mut carry = Carry {
        wakeup_due: Some(due),
        ..Carry::default()
    };

    feed(&mut carry, init, due - EARLY_FIRE_MS - 1);
    assert_eq!(carry.wakeup_due, Some(due), "an unrelated turn cleared it");

    feed(&mut carry, init, due - EARLY_FIRE_MS);
    assert_eq!(carry.wakeup_due, None);
}

#[test]
fn the_clock_reads_a_plausible_epoch() {
    assert!(now_ms() > 1_700_000_000_000);
}

#[test]
fn a_parked_agent_tells_each_change_of_the_due_time_once() {
    let mut carry = Carry::default();
    let told: Vec<_> = FRAMES
        .lines()
        .map(|line| observe_parked(&mut carry, line).wakeup)
        .collect();

    assert_eq!(told, [None, Some(Some(FAR_FUTURE_MS)), None, Some(None)]);
}
