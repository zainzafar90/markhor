use std::collections::VecDeque;

use crate::session_import::{IMPORT_TAIL, IMPORT_TEXT_CAP, ImportedMessage, ImportedRole};
use crate::session_lines::cap_text;

/* keeps the first user message and the last ones */
#[derive(Debug, Default)]
pub struct TailWindow {
    /* the message and its position */
    first: Option<(ImportedMessage, u64)>,
    recent: VecDeque<ImportedMessage>,
    total: u64,
}

impl TailWindow {
    pub fn push(&mut self, role: ImportedRole, text: &str) {
        let text = text.trim();

        if text.is_empty() {
            return;
        }

        if role == ImportedRole::Assistant
            && let Some(last) = self.recent.back_mut()
            && last.role == ImportedRole::Assistant
        {
            let joined = format!("{}\n\n{text}", last.text);

            last.text = cap_text(&joined, IMPORT_TEXT_CAP);
            return;
        }

        let message = ImportedMessage {
            role,
            text: cap_text(text, IMPORT_TEXT_CAP),
        };

        if self.first.is_none() && role == ImportedRole::User {
            self.first = Some((message.clone(), self.total));
        }

        self.total += 1;
        self.recent.push_back(message);

        if self.recent.len() > IMPORT_TAIL {
            self.recent.pop_front();
        }
    }

    pub fn first_user(&self) -> Option<&ImportedMessage> {
        self.first.as_ref().map(|(message, _)| message)
    }

    /* None when no user message was seen */
    pub fn finish(self) -> Option<(Vec<ImportedMessage>, u64)> {
        let (first, position) = self.first?;
        let mut messages: Vec<ImportedMessage> = self.recent.into();
        let window_start = self.total - messages.len() as u64;

        if position < window_start {
            messages.insert(0, first);
        }

        Some((messages, self.total))
    }
}
