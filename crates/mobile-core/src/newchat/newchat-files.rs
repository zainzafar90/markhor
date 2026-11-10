use std::sync::{Arc, PoisonError};

use markhor_contract::ids::{CommandId, ConversationId};

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_claim::Claim;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_intent::Facts;
use crate::session::session_core::{Session, stale_pairing};
use crate::wire::wire_api_writes as writes;

const CHANGED: &str =
    "These files were added for another project or agent. Remove them and add them again.";

impl NewChat {
    /* a request with no message yet */
    pub fn for_files(
        project: Option<String>,
        agent: AgentKind,
        acp_agent: Option<&str>,
    ) -> Result<Self, CoreError> {
        let placeholder = vec![];
        let native = match acp_agent {
            Some(id) => Self::parse_acp(project, id, "-".to_owned(), placeholder)?,
            None => Self::parse(project, agent, "-".to_owned(), placeholder)?,
        };

        Ok(Self {
            text: String::new(),
            ..native
        })
    }

    /* files stay with this scope */
    pub(crate) fn files_scope(&self, pairing_id: &str) -> String {
        serde_json::json!([
            pairing_id,
            self.project,
            self.harness.as_str(),
            self.acp_agent,
            self.base,
        ])
        .to_string()
    }
}

impl Session {
    /* uploads need a chat first */
    pub async fn new_chat_for_files(self: &Arc<Self>, input: NewChat) -> Result<String, CoreError> {
        if self.demo {
            return Err(CoreError::invalid("files are not available in the demo"));
        }

        let facts = self.pairing_facts()?;

        if input
            .ticket
            .as_ref()
            .is_some_and(|held| *held != facts.credential)
        {
            return Err(stale_pairing());
        }

        let scope = input.files_scope(&facts.pairing_id);
        let chat = self
            .new_chat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .stage_chat(&scope);
        let transport = self.transport()?;
        let made = writes::create_conversation(&transport, &input.body(chat)).await;

        self.guard(&transport, made)?;

        Ok(chat.to_string())
    }

    /* files send into their upload chat */
    pub(crate) fn new_chat_ids(
        &self,
        facts: &Facts,
        input: &NewChat,
        key: &str,
    ) -> Result<((ConversationId, CommandId), Option<Claim<'_>>), CoreError> {
        if let Some(ids) = self.saved_ids(facts, key) {
            return Ok((ids, None));
        }

        let mut memo = self.new_chat.lock().unwrap_or_else(PoisonError::into_inner);

        match memo.staged_chat(&input.files_scope(&facts.pairing_id)) {
            Some(_) if !memo.owns_files(&input.attachments) => Err(CoreError::invalid(CHANGED)),
            Some(chat) if !input.attachments.is_empty() => {
                let ids = memo.ids_on(key, chat);
                let claim = Claim::held(&self.new_chat, &mut memo, chat);

                Ok((ids, Some(claim)))
            }
            None if memo.has_staged() && !input.attachments.is_empty() => {
                Err(CoreError::invalid(CHANGED))
            }
            _ => Ok((memo.ids_for(key), None)),
        }
    }
}
