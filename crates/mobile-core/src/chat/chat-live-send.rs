use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use uuid::Uuid;
use zenro_contract::attachment::MAX_FILES_PER_MESSAGE;
use zenro_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use zenro_contract::ids::{AttachmentId, CommandId, RunId};

use crate::cache::cache_outbox::StoredSend;
use crate::chat::chat_composer::Facts;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live::reproject;
use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_run_check::{check_run, require_run};
use crate::chat::chat_sinks::run_guard;
use crate::chat::chat_state::Pending;
use crate::chat::chat_steer::{SendChoice, SteerInput, choose_send, steer_gate};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::{SendMode, SendReceipt};
use crate::wire::wire_api_writes as writes;
use crate::wire::wire_retry::{RetryOutcome, retry_idempotent};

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

fn run_id(text: &str) -> Result<RunId, CoreError> {
    Uuid::from_str(text)
        .map(RunId)
        .map_err(|_| CoreError::RunChanged)
}

impl ChatCtx {
    pub fn stored(&self, command: SubmitCommand) -> Result<StoredSend, CoreError> {
        Ok(StoredSend {
            origin: self.origin().ok_or(CoreError::Unpaired)?,
            conversation_id: self.id.clone(),
            command,
        })
    }

    /* disk first, so a send the user was told about survives a kill */
    pub fn persist_send(&self, item: &StoredSend) -> Result<(), CoreError> {
        self.fence()?;

        self.session
            .outbox
            .add(item.clone(), self.session.outbox.generation())
    }

    pub fn queue_pending(self: &Arc<Self>, command: SubmitCommand) -> Result<(), CoreError> {
        let item = self.stored(command.clone())?;

        self.persist_send(&item)?;

        let mut state = self.lock();

        state.live.pending.push(Pending {
            command,
            state: SendState::Sending,
        });
        reproject_pending(&self.id, &mut state);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);
        self.session.run_outbox_item(item, self.epoch);

        Ok(())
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
            turn_text: &state.turn_text,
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

    pub async fn stop_real(self: &Arc<Self>, expected: &str) -> Result<(), CoreError> {
        let transport = self.pinned()?;
        let chat = self.chat_id()?;
        let run = run_id(expected)?;

        {
            let mut state = self.lock();

            check_run(&state, Some(expected))?;

            if state.stopping {
                return Err(CoreError::NotPending);
            }

            state.stopping = true;
        }

        self.changed(&[ChatChange::Header, ChatChange::Composer]);

        let command = SubmitCommand {
            command_id: CommandId::new_v7(),
            kind: CommandKind::Interrupt,
            text: String::new(),
            settings: CommandSettings::default(),
            expected_run_id: Some(run),
            expected_environment_id: self.session.lock().environment_id,
            attachments: Vec::new(),
            images_as_files: false,
        };
        let outcome = retry_idempotent(
            || writes::submit_command(&transport, chat, &command),
            |ms| tokio::time::sleep(Duration::from_millis(ms)),
        )
        .await;
        let result = match outcome {
            RetryOutcome::Ok(_) => Ok(()),
            RetryOutcome::Unauthorized => self.session.guard(
                &transport,
                Err::<(), _>(crate::wire::wire_result::Failure::Unauthorized),
            ),
            RetryOutcome::Failed(failure) | RetryOutcome::Exhausted(failure) => {
                match run_guard(&failure) {
                    Some(changed) => Err(changed),
                    None => self.session.guard(&transport, Err::<(), _>(failure)),
                }
            }
        };

        if result.is_err() {
            self.lock().stopping = false;
            self.changed(&[ChatChange::Header, ChatChange::Composer]);
        }

        result
    }
}

fn reproject_pending(chat: &str, state: &mut crate::chat::chat_state::ChatState) {
    let last = state.live.blocks.last().map(|block| block.ordinal);

    reproject(chat, state, last);
}
