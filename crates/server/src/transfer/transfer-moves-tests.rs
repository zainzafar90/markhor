use markhor_contract::ids::{ConversationId, TransferId};
use markhor_contract::transfer_link::{ChatMove, MoveDirection, MoveStage};

use super::with_branch_note;
use crate::worktree::add::branch_for;

fn arrived() -> ChatMove {
    ChatMove {
        transfer_id: TransferId::new_v7(),
        direction: MoveDirection::From,
        stage: MoveStage::Moved,
        machine: "mac".to_owned(),
        other_conversation_id: None,
        branch_note: None,
    }
}

#[test]
fn markhor_branch_on_arrival_says_the_name_was_taken() {
    let chat = ConversationId::new_v7();
    let link = with_branch_note(arrived(), chat, Some(&branch_for(chat)));

    assert!(link.branch_note.is_some_and(|note| note.contains("taken")));
}

#[test]
fn own_branch_or_leaving_chat_has_no_note() {
    let chat = ConversationId::new_v7();

    assert_eq!(
        with_branch_note(arrived(), chat, Some("feature/x")).branch_note,
        None
    );

    let leaving = ChatMove {
        direction: MoveDirection::To,
        ..arrived()
    };

    assert_eq!(
        with_branch_note(leaving, chat, Some(&branch_for(chat))).branch_note,
        None
    );
}
