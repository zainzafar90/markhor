use markhor_contract::block::ConversationSummary;
use markhor_contract::conversation_outcome::PendingAsk;
use markhor_contract::event::RunEndStatus;

use crate::chat::chat_demo_cards::{approval, question};
use crate::chat::chat_demo_gallery::{GALLERY_TITLE, seed as gallery_seed};
use crate::chat::chat_demo_lab::lab;
use crate::chat::chat_demo_rich::{showcase, tools};
use crate::chat::chat_demo_show::{SHOW_TITLE, seed as show_seed};
use crate::chat::chat_demo_steps::{calm, looked, parked, thinking};
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_chat::{RowBody, RunEndKind, SendState};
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
            sent_at: Some("2026-11-14T09:41:00Z".to_owned()),
            recovery: Vec::new(),
            agent: Some(AgentKind::Claude),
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
            title: "Ran 1 command, edited 1 file, read 2 files, 1 failed".to_owned(),
            tools: tools(),
            running: false,
            images: Default::default(),
        },
    )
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

fn unknown() -> (String, RowBody) {
    (
        "u:unknown-demo".to_owned(),
        RowBody::User {
            text: "Retry the migration with the new config".to_owned(),
            attachments: Vec::new(),
            state: SendState::DispatchUnknown,
            command_id: Some("unknown-demo".to_owned()),
            sent_at: None,
            recovery: Vec::new(),
            agent: None,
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
        Some(PendingAsk::Unknown) | None => (None, None),
    };
    let waiting = approval_id.is_some() || question_id.is_some();
    let mut rows = vec![
        user(1, "Can you add a dark mode toggle to settings?"),
        reasoning(1),
        assistant(1, true),
        group(1),
        assistant(2, false),
        parked(1),
        looked(1),
        thinking(1),
        calm(1),
        approval(chat, approval_id),
        question(chat, question_id),
        notice(),
    ];

    if !waiting {
        rows.push(end("Finished in 2m 14s"));
    }

    if chat
        .last_run_outcome
        .as_ref()
        .is_some_and(|o| o.status == RunEndStatus::Failed)
    {
        rows.push(unknown());
    }

    Seed {
        rows,
        older: Vec::new(),
        context: 42,
    }
}

pub fn seed(chat: &ConversationSummary, lab_chat: bool) -> Seed {
    if lab_chat {
        lab()
    } else if chat.title == GALLERY_TITLE {
        gallery_seed()
    } else if chat.title == SHOW_TITLE {
        show_seed()
    } else {
        standard(chat)
    }
}

pub fn streaming_words() -> Vec<&'static str> {
    "I found the flaky `assertion`. The sync test **reads the clock twice**, so it races. I pinned the clock in the fixture and reran the suite ten times, see [the log](https://markhor.test/log) for details.".split(' ').collect()
}

#[cfg(test)]
pub fn sample_summary() -> ConversationSummary {
    serde_json::from_str::<markhor_contract::block::ConversationList>(include_str!(
        "../../../contract/fixtures/conversation-list-outcome.json"
    ))
    .ok()
    .and_then(|list| list.conversations.into_iter().next())
    .unwrap_or_else(|| unreachable!("fixture"))
}
