use std::sync::Arc;

use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind};
use markhor_contract::ids::CommandId;
use markhor_contract::queue_edit::EditCommand;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live_resolve::queued_items;
use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_suggest_cache::{COMMANDS, FILES, Key};
use crate::chat::chat_suggest_mention::{index, rank};
use crate::chat::chat_suggest_slash::slash_suggestions;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_suggest::{ComposerTrigger, Suggestions, TriggerKind};
use crate::wire::wire_api_suggest as api;

const MORE_NOTE: &str = "Keep typing to narrow the list.";
const SHORT_NOTE: &str = "Only part of a large project is listed.";
const UNKNOWN_NOTE: &str = "Commands are not known yet.";

fn demo_commands() -> Vec<AgentCommand> {
    ["review", "compact", "init"]
        .iter()
        .map(|name| AgentCommand {
            name: (*name).to_owned(),
            description: Some("Demo command".to_owned()),
            kind: AgentCommandKind::Command,
        })
        .collect()
}

fn demo_files() -> Vec<String> {
    ["README.md", "src/main.rs", "src/lib.rs"]
        .iter()
        .map(|path| (*path).to_owned())
        .collect()
}

impl ChatCtx {
    fn suggest_key(&self) -> Key {
        let context = match self.summary() {
            Some(chat) => format!(
                "{:?}/{:?}/{:?}/{:?}",
                chat.harness, chat.acp_agent, chat.project_id, chat.worktree_id
            ),
            None => format!("{:?}", self.lock().settings.agent),
        };

        (self.id.clone(), self.epoch, context)
    }

    async fn commands(&self) -> Result<Arc<Option<Vec<AgentCommand>>>, CoreError> {
        let key = self.suggest_key();

        if let Some(held) = COMMANDS.get(&key) {
            return Ok(held);
        }

        if self.session.demo {
            return Ok(Arc::new(Some(demo_commands())));
        }

        let transport = self.pinned()?;
        let result = api::agent_commands(&transport, self.chat_id()?).await;
        let reply = self.settle(&transport, result)?;
        let held = Arc::new(reply.commands);

        /* the agent or folder changed mid-fetch */
        if self.suggest_key() == key {
            COMMANDS.put(key, Arc::clone(&held));
        }

        Ok(held)
    }

    async fn files(
        &self,
    ) -> Result<Arc<(Vec<crate::chat::chat_suggest_mention::Entry>, bool)>, CoreError> {
        let key = self.suggest_key();

        if let Some(held) = FILES.get(&key) {
            return Ok(held);
        }

        let (files, truncated) = if self.session.demo {
            (demo_files(), false)
        } else {
            let transport = self.pinned()?;
            let result = api::folder_files(&transport, self.chat_id()?).await;
            let reply = self.settle(&transport, result)?;

            (reply.files, reply.truncated)
        };
        let held = Arc::new((index(&files), truncated));

        if self.suggest_key() == key {
            FILES.put(key, Arc::clone(&held));
        }

        Ok(held)
    }

    pub async fn suggest_real(&self, found: &ComposerTrigger) -> Result<Suggestions, CoreError> {
        self.fence()?;

        match found.kind {
            TriggerKind::Slash => {
                let held = self.commands().await?;
                let items = held
                    .as_ref()
                    .as_ref()
                    .map(|all| slash_suggestions(all, &found.query, found.at_start));

                Ok(Suggestions {
                    note: items.is_none().then(|| UNKNOWN_NOTE.to_owned()),
                    items: items.unwrap_or_default(),
                })
            }
            TriggerKind::Mention => {
                let held = self.files().await?;
                let (items, more) = rank(&held.0, &found.query);
                let note = if more {
                    Some(MORE_NOTE)
                } else {
                    held.1.then_some(SHORT_NOTE)
                };

                Ok(Suggestions {
                    items,
                    note: note.map(str::to_owned),
                })
            }
        }
    }

    pub async fn edit_queued_real(&self, command_id: &str, text: &str) -> Result<(), CoreError> {
        self.fence()?;

        if text.trim().is_empty() {
            return Err(CoreError::invalid("write a message first"));
        }

        if !queued_items(&self.lock())
            .iter()
            .any(|item| item.command_id == command_id)
        {
            return Err(CoreError::NotPending);
        }

        let id = uuid::Uuid::parse_str(command_id)
            .map(CommandId)
            .map_err(|_| CoreError::invalid("the message id is not valid"))?;
        let transport = self.pinned()?;
        let body = EditCommand {
            text: text.to_owned(),
        };
        let result = api::edit_queued(&transport, id, &body).await;

        self.settle(&transport, result).map(|_| ())
    }

    pub fn edit_queued_demo(&self, command_id: &str, text: &str) -> Result<(), CoreError> {
        if text.trim().is_empty() {
            return Err(CoreError::invalid("write a message first"));
        }

        let mut state = self.lock();
        let at = state.queued_at(command_id).ok_or(CoreError::NotPending)?;

        text.clone_into(&mut state.queued[at].text);
        drop(state);
        self.changed(&[ChatChange::Composer]);

        Ok(())
    }
}
