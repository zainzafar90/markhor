use super::*;

fn parent(byte: u8) -> ConversationId {
    ConversationId(Uuid::from_bytes([byte; 16]))
}

#[test]
fn the_same_key_from_the_same_chat_gives_the_same_child() {
    assert_eq!(child_chat_id(parent(1), "k"), child_chat_id(parent(1), "k"));
}

#[test]
fn another_key_or_another_parent_gives_another_child() {
    let base = child_chat_id(parent(1), "k");

    assert_ne!(base, child_chat_id(parent(1), "j"));
    assert_ne!(base, child_chat_id(parent(2), "k"));
}

#[test]
fn a_chat_its_first_message_and_a_task_never_share_an_id() {
    let chat = child_chat_id(parent(1), "k").0;

    assert_ne!(chat, first_message_id(parent(1), "k").0);
    assert_ne!(chat, task_id(parent(1), "k").0);
}

#[test]
fn joining_parts_cannot_make_two_different_messages_collide() {
    let one = message_id(parent(1), ConversationId(Uuid::from_bytes([9; 16])), "ab");
    let two = message_id(parent(1), ConversationId(Uuid::from_bytes([9; 16])), "a");

    assert_ne!(one, two);
}

#[test]
fn derived_ids_are_stable() {
    let child = ConversationId(Uuid::from_bytes([9; 16]));

    assert_eq!(
        child_chat_id(parent(7), "k").0.to_string(),
        "0535a5a2-d019-8ec9-9c44-edab25f47850"
    );
    assert_eq!(
        message_id(parent(7), child, "k").0.to_string(),
        "0009934b-1acd-85e9-8420-9704b852636c"
    );
}

#[test]
fn run_now_operations_follow_the_request_id() {
    let at = |id: &str, key| run_now_operation(parent(1), RunId(Uuid::from_u128(5)), 0, id, key);

    assert_eq!(at("1", "k"), at("1", "k"));
    assert_ne!(at("1", "k"), at("2", "k"));
    assert_ne!(at("1", "k"), at("1", "j"));
    assert_ne!(
        at("1", "k"),
        run_now_operation(parent(1), RunId(Uuid::from_u128(6)), 0, "1", "k")
    );
}

#[test]
fn a_new_session_reusing_a_request_id_gets_a_new_operation() {
    let run = RunId(Uuid::from_u128(5));

    assert_eq!(
        run_now_operation(parent(1), run, 1, "7", "k"),
        run_now_operation(parent(1), run, 1, "7", "k")
    );
    assert_ne!(
        run_now_operation(parent(1), run, 1, "7", "k"),
        run_now_operation(parent(1), run, 2, "7", "k")
    );
}
