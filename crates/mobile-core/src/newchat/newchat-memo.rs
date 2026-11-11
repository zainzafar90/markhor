use std::collections::HashMap;

use markhor_contract::ids::{AttachmentId, CommandId, ConversationId, ProjectId};

use crate::cache::cache_outbox::StoredFile;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ModelOutcome {
    Refused,
    Unconfirmed,
}

/* a retry keeps both ids, so nothing repeats */
#[derive(Default)]
pub struct Memo {
    held: Option<(String, ConversationId, CommandId)>,
    staged: Option<(String, ConversationId)>,
    staged_files: Vec<AttachmentId>,
    staged_meta: HashMap<String, StoredFile>,
    claimed: Option<ConversationId>,
    project: Option<(String, ProjectId)>,
    base_note: Option<(String, String)>,
    model_notes: HashMap<String, ModelOutcome>,
}

impl Memo {
    pub fn ids_for(&mut self, key: &str) -> (ConversationId, CommandId) {
        if let Some((held, chat, command)) = &self.held
            && held == key
        {
            return (*chat, *command);
        }

        let ids = (ConversationId::new_v7(), CommandId::new_v7());

        self.held = Some((key.to_owned(), ids.0, ids.1));

        ids
    }

    /* holds files added before the first message */
    pub fn stage_chat(&mut self, scope: &str) -> ConversationId {
        if let Some(chat) = self.staged_chat(scope) {
            return chat;
        }

        let chat = ConversationId::new_v7();

        self.staged = Some((scope.to_owned(), chat));
        self.staged_files.clear();
        self.staged_meta.clear();

        chat
    }

    pub fn clear_staged(&mut self, chat: ConversationId) {
        if self.staged.take_if(|(_, held)| *held == chat).is_some() {
            self.staged_files.clear();

            /* a claimed send still copies these */
            if self.claimed != Some(chat) {
                self.staged_meta.clear();
            }
        }
    }

    /* only the staged chat's own uploads count */
    pub fn note_file(&mut self, chat: ConversationId, file: AttachmentId) {
        if self.staged.as_ref().is_some_and(|(_, held)| *held == chat) {
            self.staged_files.push(file);
        }
    }

    pub fn note_meta(&mut self, chat: ConversationId, file: StoredFile) {
        if self.staged.as_ref().is_some_and(|(_, held)| *held == chat) {
            self.staged_meta.insert(file.attachment_id.clone(), file);
        }
    }

    pub fn meta_of(&self, id: &str) -> Option<StoredFile> {
        self.staged_meta.get(id).cloned()
    }

    pub fn drop_meta(&mut self, id: &str) {
        self.staged_meta.remove(id);
    }

    pub fn owns_files(&self, files: &[AttachmentId]) -> bool {
        files.iter().all(|file| self.staged_files.contains(file))
    }

    /* a send in flight owns the staged chat */
    pub fn claim(&mut self, chat: ConversationId) {
        self.claimed = Some(chat);
    }

    pub fn release_claim(&mut self, chat: ConversationId) {
        self.claimed.take_if(|held| *held == chat);
    }

    pub fn is_claimed(&self, chat: ConversationId) -> bool {
        self.claimed == Some(chat)
    }

    pub fn has_staged(&self) -> bool {
        self.staged.is_some()
    }

    pub fn staged_chat(&self, scope: &str) -> Option<ConversationId> {
        self.staged
            .as_ref()
            .filter(|(held, _)| held == scope)
            .map(|(_, chat)| *chat)
    }

    /* ids_for, on a chat holding files */
    pub fn ids_on(&mut self, key: &str, chat: ConversationId) -> (ConversationId, CommandId) {
        let ids = (chat, CommandId::new_v7());

        match &self.held {
            Some((held, kept_chat, command)) if held == key => (*kept_chat, *command),
            _ => {
                self.held = Some((key.to_owned(), ids.0, ids.1));

                ids
            }
        }
    }

    /* lost reply: retry replays the same id */
    pub fn project_id_for(&mut self, key: &str) -> ProjectId {
        if let Some((held, id)) = &self.project
            && held == key
        {
            return *id;
        }

        let id = ProjectId::new_v7();

        self.project = Some((key.to_owned(), id));

        id
    }

    /* a newer request's id stays held */
    pub fn forget_project(&mut self, key: &str, id: ProjectId) {
        self.project
            .take_if(|(held, held_id)| held == key && *held_id == id);
    }

    pub fn forget(&mut self) {
        self.held = None;
        self.staged = None;
        self.claimed = None;
        self.staged_files.clear();
        self.staged_meta.clear();
    }

    pub fn note_base(&mut self, chat: &str, reason: String) {
        self.base_note = Some((chat.to_owned(), reason));
    }

    pub fn take_base_note(&mut self, chat: &str) -> Option<String> {
        self.base_note
            .take_if(|(noted, _)| noted == chat)
            .map(|(_, reason)| reason)
    }

    pub fn note_model(&mut self, chat: &str, outcome: ModelOutcome) {
        self.model_notes.insert(chat.to_owned(), outcome);
    }

    pub fn take_model_note(&mut self, chat: &str) -> Option<ModelOutcome> {
        self.model_notes.remove(chat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settling_an_older_request_keeps_the_newer_id() {
        let mut memo = Memo::default();
        let first = memo.project_id_for("clone|a");
        let second = memo.project_id_for("clone|b");

        memo.forget_project("clone|a", first);

        assert_eq!(memo.project_id_for("clone|b"), second);

        memo.forget_project("clone|b", second);

        assert_ne!(memo.project_id_for("clone|b"), second);
    }
}
