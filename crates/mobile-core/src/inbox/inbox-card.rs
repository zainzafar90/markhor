use std::collections::HashMap;

use markhor_contract::block::ConversationSummary;
use markhor_contract::conversation_outcome::PendingAsk;

use crate::ffi::ffi_records::AskKind;
use crate::ffi::ffi_records_inbox::{CardAsk, CardChanges, CardStatus, InboxCard};
use crate::inbox::inbox_agent::agent_kind;
use crate::inbox::inbox_background::{LiveTasks, status_when_awake, tasks_of};
use crate::inbox::inbox_marks::{activity_ms, is_unread};
use crate::inbox::inbox_status::chat_status;
use crate::inbox::inbox_steps::Steps;
use crate::inbox::inbox_wakeup::running_of;

#[derive(Default)]
pub struct CardFacts {
    pub projects: HashMap<String, String>,
    pub steps: HashMap<String, Steps>,
    pub changes: HashMap<String, CardChanges>,
    pub waits: HashMap<String, i64>,
    pub tasks: HashMap<String, LiveTasks>,
}

pub fn status_of(chat: &ConversationSummary) -> CardStatus {
    chat_status(
        chat.status,
        chat.attention,
        is_unread(chat),
        chat.last_run_outcome.as_ref().map(|outcome| outcome.status),
    )
}

fn ask_of(chat: &ConversationSummary) -> Option<CardAsk> {
    chat.pending_ask.as_ref().and_then(|ask| match ask {
        PendingAsk::Approval {
            approval_id,
            summary,
        } => Some(CardAsk {
            kind: AskKind::Approval,
            label: summary.clone(),
            approval_id: Some(approval_id.to_string()),
            question_id: None,
        }),
        PendingAsk::Question {
            question_id,
            summary,
        } => Some(CardAsk {
            kind: AskKind::Question,
            label: summary.clone(),
            approval_id: None,
            question_id: Some(question_id.to_string()),
        }),
        PendingAsk::Unknown => None,
    })
}

fn fail_reason(chat: &ConversationSummary, status: CardStatus) -> Option<String> {
    if status != CardStatus::Failed {
        return None;
    }

    chat.last_run_outcome.as_ref()?.reason.clone()
}

fn waiting_since(chat: &ConversationSummary, id: &str, facts: &CardFacts) -> Option<i64> {
    facts.waits.get(id).copied().or_else(|| activity_ms(chat))
}

pub fn build_card(chat: &ConversationSummary, facts: &CardFacts) -> InboxCard {
    let id = chat.conversation_id.to_string();
    let live = facts.tasks.get(&id);
    let status = status_when_awake(status_of(chat), live);
    let (lines, total) = tasks_of(chat, live);
    let background = running_of(&lines, total);
    let project_id = chat.project_id.map(|project| project.to_string());
    let steps = facts.steps.get(&id).copied().unwrap_or_default();

    let waiting = (status == CardStatus::NeedsYou)
        .then(|| waiting_since(chat, &id, facts))
        .flatten();

    InboxCard {
        server_id: String::new(),
        server_name: None,
        title: chat.title.clone(),
        project_name: project_id
            .as_ref()
            .and_then(|key| facts.projects.get(key))
            .cloned(),
        agent: agent_kind(chat.harness),
        steps_done: steps.done,
        steps_total: steps.total,
        active_at_ms: activity_ms(chat).unwrap_or(0),
        waiting_since_ms: waiting,
        ask: ask_of(chat),
        fail_reason: fail_reason(chat, status),
        unsent_note: None,
        changes: facts
            .changes
            .get(&id)
            .copied()
            .filter(|_| status == CardStatus::Done),
        unread: is_unread(chat),
        pinned: chat.marks.pinned,
        background_tasks: background,
        project_id,
        status,
        id,
    }
}
