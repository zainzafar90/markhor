use markhor_contract::adapter::AdapterEvent;
use serde_json::Value;

use crate::bus::Asked;
use crate::form::{PendingForm, form_fields, questions};
use crate::launch::is_native_id;
use crate::normalize::{Normalizer, Step};

pub const MAX_SUMMARY: usize = 4 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    Permission { session: String, id: String },
    Question { session: String, id: String },
    Form { id: String, form: PendingForm },
    Settled { id: String },
}

impl Normalizer {
    /* a reconnect may announce it again */
    pub(crate) fn permission(&mut self, session: String, asked: Asked) -> Step {
        if !is_native_id(&asked.id, "per") {
            tracing::warn!(id = %format!("{:.40}", asked.id), "ignored an unsafe opencode permission id");

            return Step::relevant(Vec::new());
        }

        if !self.asked.insert(asked.id.clone()) {
            return Step::relevant(Vec::new());
        }

        let requested = AdapterEvent::ApprovalRequested {
            native_id: asked.id.clone(),
            tool_name: self.asked_tool(&asked),
            summary: summary(&asked),
            /* OpenCode "always" persists project-wide */
            can_allow_session: false,
            origin: None,
        };

        Step::asking(
            vec![requested],
            Ask::Permission {
                session,
                id: asked.id,
            },
        )
    }

    pub(crate) fn question(&mut self, session: String, id: String) -> Step {
        if !is_native_id(&id, "") || !self.asked.insert(id.clone()) {
            return Step::relevant(Vec::new());
        }

        Step::asking(Vec::new(), Ask::Question { session, id })
    }

    pub(crate) fn form(
        &mut self,
        session: String,
        id: String,
        title: &str,
        fields: &Value,
    ) -> Step {
        if !is_native_id(&id, "frm_") || !self.asked.insert(id.clone()) {
            return Step::relevant(Vec::new());
        }

        let Some(fields) = form_fields(title, fields) else {
            return Step::asking(Vec::new(), Ask::Question { session, id });
        };

        let asked = AdapterEvent::QuestionAsked {
            native_id: id.clone(),
            questions: questions(&fields),
        };

        Step::asking(
            vec![asked],
            Ask::Form {
                id,
                form: PendingForm { session, fields },
            },
        )
    }

    fn asked_tool(&self, asked: &Asked) -> String {
        if !asked.action.is_empty() {
            return asked.action.clone();
        }

        asked
            .tool
            .as_ref()
            .and_then(|tool| self.names.get(tool))
            .cloned()
            .unwrap_or_else(|| "permission".to_owned())
    }
}

pub fn summary(asked: &Asked) -> String {
    let mut text = asked.resources.join("\n");

    let has_metadata = asked
        .metadata
        .as_object()
        .is_some_and(|metadata| !metadata.is_empty());

    if has_metadata {
        if !text.is_empty() {
            text.push('\n');
        }

        text.push_str(&asked.metadata.to_string());
    }

    clip(text, MAX_SUMMARY)
}

fn clip(mut text: String, max: usize) -> String {
    if text.len() <= max {
        return text;
    }

    let mut end = max - '…'.len_utf8();

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    text.truncate(end);
    text.push('…');

    text
}

#[cfg(test)]
#[path = "approval-tests.rs"]
mod tests;
