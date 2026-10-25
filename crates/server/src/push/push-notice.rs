use serde::Serialize;
use zenro_contract::event::{Event, RunEndStatus};
use zenro_contract::ids::ConversationId;

const TITLE_CHARS: usize = 120;
const TOOL_CHARS: usize = 40;

pub struct ChatFacts {
    pub title: String,
    pub archived: bool,
}

/* the service worker shows exactly this */
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PushNotice {
    pub conversation_id: ConversationId,
    pub title: String,
    pub body: String,
    pub tag: String,
}

impl PushNotice {
    /* RFC 8030 Topic: at most 32 url-safe chars */
    pub fn topic(&self) -> String {
        self.conversation_id.0.simple().to_string()
    }

    pub fn urgent(&self) -> bool {
        self.body != "Finished"
    }
}

/* no error text: lock screens show it */
pub fn notice_body(event: &Event) -> Option<String> {
    match event {
        Event::RunEnded { status, .. } => match status {
            RunEndStatus::Completed => Some("Finished".to_owned()),
            RunEndStatus::Failed => Some("Failed".to_owned()),
            RunEndStatus::Interrupted => None,
        },
        Event::RunApprovalRequested { tool_name, .. } => {
            Some(format!("Needs approval: {}", clip(tool_name, TOOL_CHARS)))
        }
        Event::RunQuestionAsked { .. } => Some("Needs an answer".to_owned()),
        Event::RunDispatchUnknown { .. } => Some("Needs attention".to_owned()),
        _ => None,
    }
}

pub fn push_notice(
    conversation_id: ConversationId,
    event: &Event,
    chat: &ChatFacts,
) -> Option<PushNotice> {
    if chat.archived {
        return None;
    }

    let body = notice_body(event)?;
    let title = clip(chat.title.trim(), TITLE_CHARS);

    Some(PushNotice {
        conversation_id,
        title: if title.is_empty() {
            "Chat".to_owned()
        } else {
            title
        },
        body,
        tag: format!("zenro:{conversation_id}"),
    })
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }

    let mut clipped: String = text.chars().take(max - 1).collect();

    clipped.push('…');
    clipped
}

#[cfg(test)]
#[path = "push-notice-tests.rs"]
mod tests;
