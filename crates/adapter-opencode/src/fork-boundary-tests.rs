use serde_json::{Value, json};

use super::{newest_id, successor};

fn listed(ids: &[&str]) -> Vec<Value> {
    ids.iter()
        .map(|id| json!({ "id": id, "type": "assistant" }))
        .collect()
}

#[test]
fn the_cut_is_the_first_message_after_the_pinned_tail() {
    let messages = listed(&["msg_a", "msg_b", "msg_c", "msg_d"]);

    assert_eq!(
        successor(&messages, "msg_b", 200),
        Ok(Some("msg_c".to_owned()))
    );
}

#[test]
fn a_tail_that_is_still_the_newest_message_cuts_nothing() {
    let messages = listed(&["msg_a", "msg_b"]);

    assert_eq!(successor(&messages, "msg_b", 200), Ok(None));
}

#[test]
fn a_tail_opencode_no_longer_lists_still_cuts_at_the_next_id_in_order() {
    let messages = listed(&["msg_a", "msg_c"]);

    assert_eq!(
        successor(&messages, "msg_b", 200),
        Ok(Some("msg_c".to_owned()))
    );
}

#[test]
fn a_full_window_that_starts_after_the_tail_cannot_say_where_to_cut() {
    let messages = listed(&["msg_x", "msg_y", "msg_z"]);

    assert!(successor(&messages, "msg_b", 3).is_err());
}

#[test]
fn the_newest_id_is_the_last_listed_and_an_empty_session_has_none() {
    assert_eq!(
        newest_id(&listed(&["msg_a", "msg_b"])),
        Ok("msg_b".to_owned())
    );
    assert!(newest_id(&[]).is_err());
}
