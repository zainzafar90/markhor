use std::str::FromStr;
use std::sync::Arc;

use markhor_contract::attachment::MAX_FILES_PER_MESSAGE;
use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::ids::{AttachmentId, CommandId, RunId};
use uuid::Uuid;

use crate::cache::cache_outbox::{StoredFile, StoredSend};
use crate::chat::chat_composer::Facts;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_run_check::{check_run, require_run};
use crate::chat::chat_state::ChatState;
use crate::chat::chat_steer::{SendChoice, SteerInput, choose_send, steer_gate};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_composer::{SendMode, SendReceipt};

fn ids(texts: &[String]) -> Result<Vec<AttachmentId>, CoreError> {
    texts
        .iter()
        .map(|text| {
            Uuid::from_str(text)
                .map(AttachmentId)
                .map_err(|_| CoreError::invalid("an attachment id is not valid"))
        })
        .collect()
}

pub fn files_in(state: &ChatState, command: &SubmitCommand) -> Vec<StoredFile> {
    command
        .attachments
        .iter()
        .map(|id| {
            state
                .live
                .staged
                .get(&id.to_string())
                .cloned()
                .map(StoredFile::cleaned)
                .unwrap_or_else(|| StoredFile::unnamed(id.to_string()))
        })
        .collect()
}

pub fn run_id(text: &str) -> Result<RunId, CoreError> {
    Uuid::from_str(text)
        .map(RunId)
        .map_err(|_| CoreError::RunChanged)
}

impl ChatCtx {
    /* pairing and generation are read as one value */
    pub fn stored(&self, command: SubmitCommand) -> Result<(StoredSend, u64), CoreError> {
        let files = self.files_of(&command);
        let (generation, pairing_id) = self.session.outbox.admission()?;

        self.fence()?;

        let item = StoredSend::new(
            self.origin().ok_or(CoreError::Unpaired)?,
            pairing_id,
            self.id.clone(),
            command,
            files,
        );

        Ok((item, generation))
    }

    /* names come from this session's uploads */
    fn files_of(&self, command: &SubmitCommand) -> Vec<StoredFile> {
        files_in(&self.lock(), command)
    }

    /* disk first, so told sends survive a kill */
    pub fn persist_send(&self, item: &StoredSend, generation: u64) -> Result<bool, CoreError> {
        self.fence()?;

        self.session.outbox.add(item.clone(), generation)
    }

    /* unreadable saved sends must not be overtaken */
    fn require_outbox(&self) -> Result<(), CoreError> {
        match self.lock().live.outbox_error.clone() {
            Some(reason) => Err(CoreError::Storage {
                transient: true,
                reason,
            }),
            None => Ok(()),
        }
    }

    pub fn queue_pending(self: &Arc<Self>, command: SubmitCommand) -> Result<(), CoreError> {
        let (item, generation) = self.stored(command)?;

        if self.persist_send(&item, generation)? {
            self.start_pending(&item);
        }

        Ok(())
    }

    pub fn start_pending(self: &Arc<Self>, item: &StoredSend) {
        self.show_saved(item);
        self.session.wake_delivery();
    }

    pub async fn send_real(
        self: &Arc<Self>,
        facts: &Facts,
        text: String,
        attachments: Vec<String>,
        mode: SendMode,
        expected: Option<String>,
    ) -> Result<SendReceipt, CoreError> {
        self.send_with_id(
            facts,
            text,
            attachments,
            mode,
            expected,
            CommandId::new_v7(),
        )
        .await
    }

    pub async fn send_with_id(
        self: &Arc<Self>,
        facts: &Facts,
        text: String,
        attachments: Vec<String>,
        mode: SendMode,
        expected: Option<String>,
        command_id: CommandId,
    ) -> Result<SendReceipt, CoreError> {
        self.fence()?;
        self.require_outbox()?;

        if text.trim().is_empty() && attachments.is_empty() {
            return Err(CoreError::invalid("write a message first"));
        }

        if attachments.len() > MAX_FILES_PER_MESSAGE {
            return Err(CoreError::invalid("too many attachments"));
        }

        let files = ids(&attachments)?;
        let state = self.lock();

        if mode == SendMode::Steer {
            require_run(&state, expected.as_deref())?;
        } else {
            check_run(&state, expected.as_deref())?;
        }

        let gate = steer_gate(&SteerInput {
            run_id: state.run_id.as_deref().filter(|_| state.running),
            turn_text: state.turn_text.as_deref(),
            can_steer: facts.can_steer,
            stopping: state.stopping,
            offline: facts.offline,
            staged: u32::try_from(files.len()).unwrap_or(u32::MAX),
            text: &text,
        });
        let (kind, used, run) = match choose_send(&gate, mode) {
            SendChoice::Blocked(reason) => return Err(CoreError::Invalid { reason }),
            SendChoice::Steer => (CommandKind::Steer, SendMode::Steer, state.run_id.clone()),
            SendChoice::Queue => (CommandKind::QueueNext, SendMode::Queue, None),
        };

        drop(state);

        let skip_idle_compaction = self.session.take_skip_idle(&self.id, &text);
        let command = SubmitCommand {
            command_id,
            kind,
            text,
            settings: CommandSettings::default(),
            expected_run_id: run.as_deref().map(run_id).transpose()?,
            expected_environment_id: self.session.lock().environment_id,
            attachments: files,
            images_as_files: false,
            skip_idle_compaction,
            retry_of: None,
        };
        let receipt = SendReceipt {
            command_id: command.command_id.to_string(),
            mode: used,
        };

        if !self.hold_for_uploads(&command) {
            self.queue_pending(command)?;
        }

        self.forget_draft_files();

        Ok(receipt)
    }
}
