use std::str::FromStr;
use std::sync::{Arc, PoisonError};

use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::attachment::MAX_FILES_PER_MESSAGE;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{AttachmentId, ConversationId, ProjectId};
use markhor_contract::write::{ConversationMode, CreateConversation};
use uuid::Uuid;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_newchat::NewChatChoices;
use crate::newchat::newchat_choices::{clean_base, clean_model};
use crate::newchat::newchat_intent::CreateFail;
use crate::newchat::newchat_options::harness_of;
use crate::session::session_core::{Session, stale_pairing};
use crate::wire::wire_result::into_core;

pub struct NewChat {
    pub project: Option<ProjectId>,
    pub harness: Harness,
    /* set only with the acp harness */
    pub acp_agent: Option<AcpAgentId>,
    pub text: String,
    pub attachments: Vec<AttachmentId>,
    pub model: Option<String>,
    /* a branch to start a worktree from */
    pub base: Option<String>,
    /* the pairing the person chose */
    pub ticket: Option<String>,
}

fn attachment_id(text: &str) -> Result<AttachmentId, CoreError> {
    Uuid::from_str(text)
        .map(AttachmentId)
        .map_err(|_| CoreError::invalid("an attachment id is not valid"))
}

fn project_id(text: &str) -> Result<ProjectId, CoreError> {
    Uuid::from_str(text)
        .map(ProjectId)
        .map_err(|_| CoreError::invalid("the project is not a valid id"))
}

impl NewChat {
    pub fn parse(
        project: Option<String>,
        agent: AgentKind,
        text: String,
        attachments: Vec<String>,
    ) -> Result<Self, CoreError> {
        if text.trim().is_empty() && attachments.is_empty() {
            return Err(CoreError::invalid("write a message first"));
        }

        if attachments.len() > MAX_FILES_PER_MESSAGE {
            return Err(CoreError::invalid("too many attachments"));
        }

        Ok(Self {
            project: project.as_deref().map(project_id).transpose()?,
            harness: harness_of(agent)?,
            acp_agent: None,
            text,
            attachments: attachments
                .iter()
                .map(String::as_str)
                .map(attachment_id)
                .collect::<Result<_, _>>()?,
            model: None,
            base: None,
            ticket: None,
        })
    }

    pub fn with_choices(self, choices: NewChatChoices) -> Result<Self, CoreError> {
        Ok(Self {
            model: clean_model(choices.model)?,
            base: clean_base(choices.base_branch)?,
            ticket: choices.ticket,
            ..self
        })
    }

    /* the same request maps to the same ids */
    pub(crate) fn key(&self, pairing_id: &str) -> String {
        serde_json::json!([
            pairing_id,
            self.project,
            self.harness.as_str(),
            self.acp_agent,
            self.model,
            self.base,
            self.attachments,
            self.text,
        ])
        .to_string()
    }

    pub fn body(&self, chat: ConversationId) -> CreateConversation {
        CreateConversation {
            conversation_id: chat,
            title: None,
            cwd: None,
            harness: Some(self.harness),
            acp_agent: self.acp_agent.clone(),
            project_id: self.project,
            mode: self.base.as_ref().map(|_| ConversationMode::Worktree),
            subagents: None,
            base: self.base.clone(),
            branch: None,
            reuse_worktree: None,
        }
    }
}

impl Session {
    pub(crate) fn create_error(&self, fail: CreateFail) -> CoreError {
        match fail {
            CreateFail::Unpaired => CoreError::Unpaired,
            CreateFail::Stale => stale_pairing(),
            CreateFail::Failed(failure) | CreateFail::Exhausted(failure) => {
                self.scrubbed(into_core(failure))
            }
        }
    }

    /* intent saved first, so a kill loses nothing */
    pub async fn create_chat(self: &Arc<Self>, input: NewChat) -> Result<String, CoreError> {
        if self.demo {
            return self.create_demo_chat(&input).await;
        }

        let facts = self.pairing_facts()?;

        if input
            .ticket
            .as_ref()
            .is_some_and(|held| *held != facts.credential)
        {
            return Err(stale_pairing());
        }

        let key = input.key(&facts.pairing_id);
        let (chat, command) = match self.saved_ids(&facts, &key) {
            Some(ids) => ids,
            None => self
                .new_chat
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .ids_for(&key),
        };
        let record = self.save_intent(&input, (chat, command), &facts)?;

        if let Err(fail) = self.run_create(&record, facts.pairing_gen).await {
            self.settle_failed_create(&record, &fail);

            return Err(self.create_error(fail));
        }

        match self.outbox.confirm_create(&record) {
            Ok(true) => {}
            Ok(false) => {
                self.release_attempt(&record);

                return Err(stale_pairing());
            }
            Err(error) => {
                /* the intent stays retryable under the same ids */
                self.outbox.end_attempt(&record.id());

                return Err(error);
            }
        }

        self.new_chat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .forget();

        let mut sent = record;

        sent.create = None;
        self.show_created(&sent);
        self.wake_delivery();

        /* so opening the chat finds its list entry */
        if let Err(error) = self.refresh_list().await {
            tracing::debug!(class = error.class(), "list fetch after create failed");
        }

        Ok(chat.to_string())
    }
}
