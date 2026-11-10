use markhor_contract::adapter::{AdapterEvent, QuestionAnswer};
use markhor_contract::question::{AgentQuestion, QuestionOption};
use serde_json::Value;
use tokio::time::Instant;

use crate::dialog_timeout::dialog_timeout;
use crate::extension::GUARD_TITLE;
use crate::wire::{dialog_cancel_line, dialog_confirm_line, dialog_value_line, text_at};

/* extension ui requests; pi itself never asks */
pub enum Dialog {
    Guard {
        id: Value,
        path: String,
    },
    Ask {
        pending: Pending,
        event: Box<AdapterEvent>,
    },
    Ignore,
}

pub enum Asked {
    Confirm,
    Select(Vec<String>),
    Text,
}

pub struct Pending {
    pub id: Value,
    pub asked: Asked,
    /* pi resolves it alone after this */
    pub expires: Option<Instant>,
}

pub fn classify(body: &Value) -> Dialog {
    let id = body.get("id").cloned().unwrap_or(Value::Null);
    let native_id = text_at(body, "/id").to_owned();
    let title = text_at(body, "/title");

    let (asked, event) = match text_at(body, "/method") {
        "input" if title == GUARD_TITLE => {
            let path = text_at(body, "/placeholder").to_owned();

            return Dialog::Guard { id, path };
        }
        "confirm" => (
            Asked::Confirm,
            AdapterEvent::ApprovalRequested {
                native_id,
                tool_name: "pi extension".to_owned(),
                summary: joined(title, text_at(body, "/message")),
                can_allow_session: false,
                origin: None,
            },
        ),
        "select" => {
            let options = labels(body);
            let question = question(&native_id, title, &options);

            (Asked::Select(options), asked(native_id, question))
        }
        "input" | "editor" => {
            let question = question(&native_id, title, &[]);

            (Asked::Text, asked(native_id, question))
        }
        _ => return Dialog::Ignore,
    };

    Dialog::Ask {
        pending: Pending {
            id,
            asked,
            expires: dialog_timeout(&body["timeout"]).map(|after| Instant::now() + after),
        },
        event: Box::new(event),
    }
}

impl Pending {
    pub fn decision_line(&self, allow: bool) -> String {
        match self.asked {
            Asked::Confirm => dialog_confirm_line(&self.id, allow),
            _ => dialog_cancel_line(&self.id),
        }
    }

    /* an answer outside the offered options cancels */
    pub fn answer_line(&self, answer: &QuestionAnswer) -> String {
        let first = answer.answers.first();
        let label = first.and_then(|item| item.labels.first());
        let value = match &self.asked {
            _ if answer.skipped => None,
            Asked::Select(options) => label.filter(|label| options.contains(label)),
            Asked::Text => first.and_then(|item| item.other.as_ref()).or(label),
            Asked::Confirm => None,
        };

        match value {
            Some(value) => dialog_value_line(&self.id, value),
            None => dialog_cancel_line(&self.id),
        }
    }

    pub fn refusal_line(&self) -> String {
        dialog_cancel_line(&self.id)
    }
}

fn asked(native_id: String, question: AgentQuestion) -> AdapterEvent {
    AdapterEvent::QuestionAsked {
        native_id,
        questions: vec![question],
    }
}

fn question(native_id: &str, title: &str, options: &[String]) -> AgentQuestion {
    AgentQuestion {
        id: native_id.to_owned(),
        header: "pi".to_owned(),
        question: title.to_owned(),
        options: options
            .iter()
            .map(|label| QuestionOption {
                label: label.clone(),
                description: String::new(),
            })
            .collect(),
        multi_select: false,
        allow_other: options.is_empty(),
    }
}

fn labels(body: &Value) -> Vec<String> {
    body.get("options")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn joined(title: &str, message: &str) -> String {
    if message.is_empty() {
        return title.to_owned();
    }

    format!("{title}\n{message}")
}
