use std::str::FromStr;
use std::sync::Arc;

use uuid::Uuid;
use zenro_contract::attachment::MAX_FILES_PER_MESSAGE;
use zenro_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use zenro_contract::ids::{AttachmentId, CommandId, RunId};

use crate::cache::cache_outbox::{StoredFile, StoredSend};
use crate::chat::chat_composer::Facts;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live::reproject;
use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_run_check::{check_run, require_run};
use crate::chat::chat_state::Pending;
use crate::chat::chat_steer::{SendChoice, SteerInput, choose_send, steer_gate};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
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

pub fn run_id(text: &str) -> Result<RunId, CoreError> {
    Uuid::from_str(text)
        .map(RunId)
        .map_err(|_| CoreError::RunChanged)
}

impl ChatCtx {
    pub fn stored(&self, command: SubmitCommand) -> Result<StoredSend, CoreError> {
        let files = self.files_of(&command);
        let pairing_id = self
            .session
            .lock()
            .pairing
            .as_ref()
            .map(|each| each.pairing_id.clone())
            .ok_or(CoreError::Unpaired)?;

        Ok(StoredSend::new(
            self.origin().ok_or(CoreError::Unpaired)?,
            pairing_id,
            self.id.clone(),
            command,
            files,
        ))
    }

    /* names from the uploads of this session; a relaunch has none */
    fn files_of(&self, command: &SubmitCommand) -> Vec<StoredFile> {
        let state = self.lock();

        command
            .attachments
            .iter()
            .map(|id| {
                state
                    .live
                    .staged
                    .get(&id.to_string())
                    .cloned()
                    .unwrap_or_else(|| StoredFile::unnamed(id.to_string()))
            })
            .collect()
    }

    /* disk first, so a send the user was told about survives a kill; false: already held */
    pub fn persist_send(&self, item: &StoredSend) -> Result<bool, CoreError> {
        let generation = self.fenced_generation()?;

        self.session.outbox.add(item.clone(), generation)
    }

    /* read before the fence: a wipe after it must reject the write */
    pub fn fenced_generation(&self) -> Result<u64, CoreError> {
        let generation = self.session.outbox.generation();

        self.fence()?;

        Ok(generation)
    }

    /* a saved send that cannot be read must not be overtaken */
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
        let item = self.stored(command)?;

        if self.persist_send(&item)? {
            self.start_pending(&item);
        }

        Ok(())
    }

    /* the saved send gets its row and its delivery */
    pub fn start_pending(self: &Arc<Self>, item: &StoredSend) {
        let mut state = self.lock();

        state.live.pending.push(Pending {
            command: item.command.clone(),
            state: SendState::Sending,
            files: item.files.clone(),
        });
        reproject_pending(&self.id, &mut state);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);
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

        let command = SubmitCommand {
            command_id: CommandId::new_v7(),
            kind,
            text,
            settings: CommandSettings::default(),
            expected_run_id: run.as_deref().map(run_id).transpose()?,
            expected_environment_id: self.session.lock().environment_id,
            attachments: files,
            images_as_files: false,
        };
        let receipt = SendReceipt {
            command_id: command.command_id.to_string(),
            mode: used,
        };

        self.queue_pending(command)?;

        Ok(receipt)
    }
}

fn reproject_pending(chat: &str, state: &mut crate::chat::chat_state::ChatState) {
    let last = state.live.blocks.last().map(|block| block.ordinal);

    reproject(chat, state, last);
}
