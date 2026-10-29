use zenro_contract::block::ConversationSummary;
use zenro_contract::conversation_outcome::PendingAsk;

use crate::chat::chat_demo_lab::lab;
use crate::chat::chat_demo_rich::{showcase, tools};
use crate::demo::demo_ids::id;
use crate::ffi::ffi_records_ask::{QuestionChoice, QuestionItem};
use crate::ffi::ffi_records_chat::{AskState, RowBody, RunEndKind, SendState};
use crate::rich::rich_build::{para, plain};

pub const LAB_ID: &str = "lab-600";

pub const PAGE_TURNS: usize = 100;

pub type Rows = Vec<(String, RowBody)>;

pub struct Seed {
    pub rows: Rows,
    pub older: Vec<Rows>,
    pub context: u8,
}

pub fn user(n: usize, words: &str) -> (String, RowBody) {
    (
        format!("u{n}"),
        RowBody::User {
            text: words.to_owned(),
            attachments: Vec::new(),
            state: SendState::Sent,
            command_id: None,
            sent_at: None,
        },
    )
}

pub fn assistant(n: usize, long: bool) -> (String, RowBody) {
    let blocks = if long {
        showcase()
    } else {
        vec![para(vec![plain(&format!(
            "Done with step {n}. Tests pass."
        ))])]
    };

    (
        format!("a{n}"),
        RowBody::Assistant {
            blocks,
            streaming: false,
        },
    )
}

pub fn reasoning(n: usize) -> (String, RowBody) {
    (
        format!("r{n}"),
        RowBody::Reasoning {
            summary: "Checking where the theme is stored".to_owned(),
            text: "The theme lives in settings. I will read it on launch, then add the row."
                .to_owned(),
        },
    )
}

pub fn group(n: usize) -> (String, RowBody) {
    (
        format!("t{n}"),
        RowBody::ToolGroup {
            title: "Read 2 files · edited 1 file · ran 1 command · 1 failed".to_owned(),
            tools: tools(),
            running: false,
        },
    )
}

fn approval(chat: &ConversationSummary, pending: Option<String>) -> (String, RowBody) {
    let approval_id = pending.clone().unwrap_or_else(|| uuid_text('d', 9));

    (
        format!("apr:{approval_id}"),
        RowBody::Approval {
            conversation_id: chat.conversation_id.to_string(),
            approval_id,
            tool_name: "Bash".to_owned(),
            summary: "touch zenro-approval-test".to_owned(),
            state: if pending.is_some() {
                AskState::Pending
            } else {
                AskState::Allowed
            },
        },
    )
}

fn question(chat: &ConversationSummary, pending: Option<String>) -> (String, RowBody) {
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

fn end(label: &str) -> (String, RowBody) {
    (
        "end".to_owned(),
        RowBody::RunEnd {
            kind: RunEndKind::Completed,
            label: label.to_owned(),
        },
    )
}

fn notice() -> (String, RowBody) {
    (
        "notice".to_owned(),
        RowBody::Notice {
            text: "Queue resumed after the restart.".to_owned(),
        },
    )
}

fn standard(chat: &ConversationSummary) -> Seed {
    let (approval_id, question_id) = match &chat.pending_ask {
        Some(PendingAsk::Approval { approval_id, .. }) => (Some(approval_id.to_string()), None),
        Some(PendingAsk::Question { question_id, .. }) => (None, Some(question_id.to_string())),
        None => (None, None),
    };
    let waiting = approval_id.is_some() || question_id.is_some();
    let mut rows = vec![
        user(1, "Can you add a dark mode toggle to settings?"),
        reasoning(1),
        assistant(1, true),
        group(1),
        assistant(2, false),
        approval(chat, approval_id),
        question(chat, question_id),
        notice(),
    ];

    if !waiting {
        rows.push(end("Finished in 2m 14s"));
    }

    Seed {
        rows,
        older: Vec::new(),
        context: 42,
    }
}

pub fn seed(chat: &ConversationSummary, lab_chat: bool) -> Seed {
    if lab_chat { lab() } else { standard(chat) }
}

pub fn streaming_words() -> Vec<&'static str> {
    "I found the flaky `assertion`. The sync test **reads the clock twice**, so it races. I pinned the clock in the fixture and reran the suite ten times, see [the log](https://zenro.test/log) for details.".split(' ').collect()
}
