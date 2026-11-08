use serde_json::{Value, json};

use super::{require_sent, successor, turn_tail};

fn listed(ids: &[&str]) -> Vec<Value> {
    ids.iter()
        .map(|id| json!({ "id": id, "type": "assistant" }))
        .collect()
}

fn ids(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| (*id).to_owned()).collect()
}

#[test]
fn the_cut_is_the_next_message_in_history_order_not_the_next_id() {
    let messages = listed(&["msg_a", "msg_x2", "msg_x1", "msg_x3"]);

    assert_eq!(
        successor(&messages, "msg_x2"),
        Ok(Some("msg_x1".to_owned()))
    );
}

#[test]
fn a_tail_that_is_still_the_newest_message_cuts_nothing() {
    let messages = listed(&["msg_a", "msg_b"]);

    assert_eq!(successor(&messages, "msg_b"), Ok(None));
}

#[test]
fn a_pin_missing_from_history_cannot_be_cut_at() {
    let messages = listed(&["msg_a", "msg_c"]);

    assert!(successor(&messages, "msg_b").is_err());
}

#[test]
fn a_turn_ends_before_the_next_runs_prompt_even_when_ids_do_not_sort() {
    let messages = listed(&["p1", "a1", "idle1", "p2", "a2"]);

    assert_eq!(
        turn_tail(&messages, "p1", &ids(&["p2"])),
        Ok("idle1".to_owned())
    );
}

#[test]
fn later_runs_the_history_never_received_do_not_end_the_turn() {
    let messages = listed(&["p1", "a1", "p3", "a3"]);

    assert_eq!(
        turn_tail(&messages, "p1", &ids(&["p2", "p3"])),
        Ok("a1".to_owned())
    );
}

#[test]
fn the_last_turn_ends_at_the_newest_message() {
    let messages = listed(&["p1", "a1", "p2", "a2"]);

    assert_eq!(turn_tail(&messages, "p2", &[]), Ok("a2".to_owned()));
}

#[test]
fn a_run_whose_prompt_never_reached_opencode_has_no_tail() {
    let messages = listed(&["p1", "a1"]);

    assert!(turn_tail(&messages, "p2", &[]).is_err());
}

#[test]
fn a_cut_prompt_missing_from_history_never_reached_opencode() {
    let messages = listed(&["p1", "a1"]);

    assert_eq!(require_sent(&messages, "p1"), Ok(()));
    assert!(require_sent(&messages, "p2").is_err());
}
