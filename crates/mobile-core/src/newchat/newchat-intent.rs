use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::ids::{CommandId, ConversationId, EnvironmentId};

use crate::cache::cache_outbox::{Phase, StoredFile, StoredSend};
use crate::ffi::ffi_error::CoreError;
use crate::newchat::newchat_create::NewChat;
use crate::session::session_core::{Pinned, Session, stale_pairing};
use crate::wire::wire_api_writes as writes;
use crate::wire::wire_result::{Failure, into_core};
use crate::wire::wire_retry::{RetryOutcome, retry_while};

pub enum CreateFail {
    Unpaired,
    Stale,
    Failed(Failure),
    Exhausted(Failure),
}

pub(crate) struct Facts {
    pub origin: String,
    pub pairing_id: String,
    pub environment: EnvironmentId,
    pub pairing_gen: u64,
}

impl Session {
    pub(crate) fn save_intent(
        &self,
        input: &NewChat,
        (chat, command): (ConversationId, CommandId),
        facts: &Facts,
        generation: u64,
    ) -> Result<StoredSend, CoreError> {
        let send = SubmitCommand {
            command_id: command,
            kind: CommandKind::QueueNext,
            text: input.text.clone(),
            settings: CommandSettings::default(),
            expected_run_id: None,
            expected_environment_id: Some(facts.environment),
            attachments: input.attachments.clone(),
            images_as_files: false,
        };
        let files = input
            .attachments
            .iter()
            .map(|id| StoredFile::unnamed(id.to_string()))
            .collect();
        let mut item = StoredSend::new(
            facts.origin.clone(),
            facts.pairing_id.clone(),
            chat.to_string(),
            send,
            files,
        )
        .with_create(input.body(chat));
        let id = item.id();

        /* owned from the first write, so the worker cannot also create it */
        item.in_flight = true;

        if self.outbox.add(item.clone(), generation)? {
            item.attempt = self.outbox.attempt_of(&id).ok_or(CoreError::Unpaired)?;

            return Ok(item);
        }

        self.outbox
            .claim_create(Some(&id), |_| true)
            .ok_or_else(|| CoreError::invalid("This chat is already starting. Wait a moment."))
    }

    pub(crate) fn pairing_facts(&self) -> Result<Facts, CoreError> {
        let state = self.lock();
        let pairing = state.pairing.as_ref().ok_or(CoreError::Unpaired)?;
        let environment = state.environment_id.ok_or_else(|| CoreError::Offline {
            reason: "the server has not answered yet".to_owned(),
        })?;

        Ok(Facts {
            origin: pairing.origin.clone(),
            pairing_id: pairing.pairing_id.clone(),
            environment,
            pairing_gen: state.pairing_gen,
        })
    }

    /* one create for a saved intent; every attempt and the result check its pairing */
    pub(crate) async fn run_create(
        self: &Arc<Self>,
        record: &StoredSend,
        pairing_gen: u64,
    ) -> Result<(), CreateFail> {
        let Some(body) = record.create.clone() else {
            return Err(CreateFail::Stale);
        };
        let epoch = AtomicU64::new(0);
        let outcome = retry_while(
            || self.pinned_for(record, pairing_gen),
            |pinned: Pinned| {
                epoch.store(pinned.epoch, Ordering::Relaxed);

                let body = &body;

                async move { writes::create_conversation(&pinned, body).await }
            },
            |ms| tokio::time::sleep(Duration::from_millis(ms)),
        )
        .await;

        match outcome {
            Some(RetryOutcome::Ok(_)) if self.pinned_for(record, pairing_gen).is_some() => Ok(()),
            Some(RetryOutcome::Ok(_)) | None => Err(CreateFail::Stale),
            Some(RetryOutcome::Unauthorized) if self.unpaired_if(epoch.load(Ordering::Relaxed)) => {
                Err(CreateFail::Unpaired)
            }
            Some(RetryOutcome::Unauthorized) => Err(CreateFail::Stale),
            Some(RetryOutcome::Failed(failure)) => Err(CreateFail::Failed(failure)),
            Some(RetryOutcome::Exhausted(failure)) => Err(CreateFail::Exhausted(failure)),
        }
    }

    pub(crate) fn create_error(&self, fail: CreateFail) -> CoreError {
        match fail {
            CreateFail::Unpaired => CoreError::Unpaired,
            CreateFail::Stale => stale_pairing(),
            CreateFail::Failed(failure) | CreateFail::Exhausted(failure) => {
                self.scrubbed(into_core(failure))
            }
        }
    }

    /* the saved first message appears in every chat already open on it */
    pub(crate) fn show_created(&self, record: &StoredSend) {
        self.live_chats()
            .iter()
            .filter(|ctx| ctx.id == record.conversation_id)
            .for_each(|ctx| ctx.show_saved(record));
    }

    pub(crate) fn drop_intent(&self, record: &StoredSend) {
        if let Err(error) = self
            .outbox
            .remove_if(&record.id(), Phase::Deliver, record.attempt)
        {
            tracing::warn!(class = error.class(), "could not drop a new chat intent");
        }
    }

    /* the worker's turn on a create left by a kill; false: the outbox could not be written */
    pub(crate) async fn drive_create(
        self: &Arc<Self>,
        record: StoredSend,
        pairing_gen: u64,
    ) -> bool {
        let ended = self.run_create(&record, pairing_gen).await;

        self.outbox.end_attempt(&record.id());

        match ended {
            Ok(()) => self.confirmed_create(&record),
            Err(CreateFail::Failed(failure)) => {
                tracing::debug!(class = failure.class(), "new chat refused");

                self.give_up(&record)
            }
            Err(CreateFail::Exhausted(failure)) => {
                tracing::debug!(class = failure.class(), "new chat not confirmed");

                self.give_up_unless_woken(&record)
            }
            Err(CreateFail::Unpaired | CreateFail::Stale) => true,
        }
    }

    fn confirmed_create(self: &Arc<Self>, record: &StoredSend) -> bool {
        match self.outbox.confirm_create(&record.id(), record.attempt) {
            Ok(confirmed) => {
                if confirmed {
                    let mut sent = record.clone();

                    sent.create = None;
                    self.show_created(&sent);
                    self.request_refresh(0);
                }

                true
            }
            Err(error) => {
                tracing::warn!(class = error.class(), "could not update the outbox");

                false
            }
        }
    }
}
