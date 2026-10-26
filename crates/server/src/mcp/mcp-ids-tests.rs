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
fn ids_are_the_ones_earlier_versions_derived() {
    let child = ConversationId(Uuid::from_bytes([9; 16]));

    assert_eq!(
        child_chat_id(parent(7), "k").0.to_string(),
        "588a10b3-1654-8bdb-91df-9b46b98d7a01"
    );
    assert_eq!(
        message_id(parent(7), child, "k").0.to_string(),
        "8c6968b1-51a4-8a0f-8a48-91b9e8047a46"
    );
}
