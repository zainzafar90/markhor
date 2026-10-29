use std::str::FromStr;
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use uuid::Uuid;
use zenro_contract::attachment::MAX_FILES_PER_MESSAGE;
use zenro_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use zenro_contract::harness::Harness;
use zenro_contract::ids::{AttachmentId, ConversationId, EnvironmentId, ProjectId};
use zenro_contract::write::CreateConversation;

use crate::cache::cache_outbox::{StoredFile, StoredSend};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_options::harness_of;
use crate::session::session_core::Session;
use crate::wire::wire_api_writes as writes;
use crate::wire::wire_result::Failure;
use crate::wire::wire_retry::{RetryOutcome, retry_idempotent};

pub struct NewChat {
    pub project: Option<ProjectId>,
    pub harness: Harness,
    pub text: String,
    pub attachments: Vec<AttachmentId>,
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
            text,
            attachments: attachments
                .iter()
                .map(String::as_str)
                .map(attachment_id)
                .collect::<Result<_, _>>()?,
        })
    }

    /* the same request, typed again, maps to the same ids */
    fn key(&self, pairing_id: &str) -> String {
        let project = self.project.map(|id| id.to_string()).unwrap_or_default();
        let files: Vec<String> = self.attachments.iter().map(ToString::to_string).collect();

        format!(
            "{pairing_id}|{project}|{}|{}|{}",
            self.harness.as_str(),
            files.join(","),
            self.text
        )
    }

    pub fn body(&self, chat: ConversationId) -> CreateConversation {
        CreateConversation {
            conversation_id: chat,
            title: None,
            cwd: None,
            harness: Some(self.harness),
            acp_agent: None,
            project_id: self.project,
            mode: None,
            subagents: None,
            base: None,
            branch: None,
            reuse_worktree: None,
        }
    }
}

impl Session {
    /* make the chat, then save its first message to the outbox under one command id */
    pub async fn create_chat(self: &Arc<Self>, input: NewChat) -> Result<String, CoreError> {
        if self.demo {
            return self.create_demo_chat(&input).await;
        }

        let outbox_generation = self.outbox.generation();
        let (origin, pairing_id, environment) = self.pairing_facts()?;
        let (chat, command) = self
            .new_chat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .ids_for(&input.key(&pairing_id));

        self.make_conversation(&input, chat).await?;

        let send = SubmitCommand {
            command_id: command,
            kind: CommandKind::QueueNext,
            text: input.text.clone(),
            settings: CommandSettings::default(),
            expected_run_id: None,
            expected_environment_id: environment,
            attachments: input.attachments.clone(),
            images_as_files: false,
        };
        let files = input
            .attachments
            .iter()
            .map(|id| StoredFile::unnamed(id.to_string()))
            .collect();
        let item = StoredSend::new(origin, pairing_id, chat.to_string(), send, files);

        self.outbox.add(item, outbox_generation)?;
        self.new_chat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .forget();
        self.wake_delivery();

        /* so opening the chat finds its list entry */
        if let Err(error) = self.refresh_list().await {
            tracing::debug!(class = error.class(), "list fetch after create failed");
        }

        Ok(chat.to_string())
    }

    fn pairing_facts(&self) -> Result<(String, String, Option<EnvironmentId>), CoreError> {
        let state = self.lock();
        let pairing = state.pairing.as_ref().ok_or(CoreError::Unpaired)?;

        Ok((
            pairing.origin.clone(),
            pairing.pairing_id.clone(),
            state.environment_id,
        ))
    }

    async fn make_conversation(
        self: &Arc<Self>,
        input: &NewChat,
        chat: ConversationId,
    ) -> Result<(), CoreError> {
        let transport = self.transport()?;
        let body = input.body(chat);
        let outcome = retry_idempotent(
            || writes::create_conversation(&transport, &body),
            |ms| tokio::time::sleep(Duration::from_millis(ms)),
        )
        .await;

        match outcome {
            RetryOutcome::Ok(_) => Ok(()),
            RetryOutcome::Unauthorized => {
                self.guard(&transport, Err::<(), _>(Failure::Unauthorized))
            }
            RetryOutcome::Failed(failure) | RetryOutcome::Exhausted(failure) => {
                self.guard(&transport, Err::<(), _>(failure))
            }
        }
    }
}
