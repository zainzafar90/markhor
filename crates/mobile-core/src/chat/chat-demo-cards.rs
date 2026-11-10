use markhor_contract::block::ConversationSummary;

use crate::demo::demo_ids::id;
use crate::ffi::ffi_records_ask::{QuestionChoice, QuestionItem};
use crate::ffi::ffi_records_chat::{AskState, RowBody};

pub fn approval(chat: &ConversationSummary, pending: Option<String>) -> (String, RowBody) {
    let approval_id = pending.clone().unwrap_or_else(|| uuid_text('d', 9));

    (
        format!("apr:{approval_id}"),
        RowBody::Approval {
            conversation_id: chat.conversation_id.to_string(),
            approval_id,
            tool_name: "Bash".to_owned(),
            summary: "touch markhor-approval-test".to_owned(),
            state: if pending.is_some() {
                AskState::Pending
            } else {
                AskState::Allowed
            },
            origin: Some("Explore".to_owned()),
        },
    )
}

pub fn question(chat: &ConversationSummary, pending: Option<String>) -> (String, RowBody) {
    let question_id = pending.clone().unwrap_or_else(|| uuid_text('f', 9));
    let choice = |label: &str| QuestionChoice {
        label: label.to_owned(),
        description: String::new(),
    };
    let item = QuestionItem {
        id: "runner".to_owned(),
        header: "Runner".to_owned(),
        question: "Which test runner should I use?".to_owned(),
        options: vec![choice("Vitest"), choice("Jest")],
        multi_select: false,
        allow_other: true,
    };

    (
        format!("qst:{question_id}"),
        RowBody::Question {
            conversation_id: chat.conversation_id.to_string(),
            question_id,
            headline: "Which test runner should I use?".to_owned(),
            items: vec![item],
            state: if pending.is_some() {
                AskState::Pending
            } else {
                AskState::Answered
            },
        },
    )
}

fn uuid_text(kind: char, n: u16) -> String {
    id(kind, n).map(|uuid| uuid.to_string()).unwrap_or_default()
}
