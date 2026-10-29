use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, MutexGuard, PoisonError};
use std::time::Duration;

use zenro_contract::command::CommandStatus;

use crate::cache::cache_outbox::{Phase, StoredSend};
use crate::chat::chat_project_bits::send_state;
use crate::ffi::ffi_records_chat::SendState;
use crate::session::session_core::{Pinned, Session};
use crate::session::session_deliveries::Deliveries;
use crate::session::session_ids::conversation_id;
use crate::wire::wire_api_writes as writes;
use crate::wire::wire_retry::{RetryOutcome, retry_while};

const STORE_BACKOFF: Duration = Duration::from_secs(5);

impl Session {
    pub fn deliveries(&self) -> MutexGuard<'_, Deliveries> {
        self.deliveries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /* a new send, a launch or a reconnect: the pairing's one worker looks again */
    pub fn wake_delivery(self: &Arc<Self>) {
        let pairing_gen = self.lock().pairing_gen;

        if !self.deliveries().claim(pairing_gen) {
            self.deliveries().remember_wake();

            return;
        }

        let session = Arc::clone(self);

        self.handle.spawn(async move {
            session.deliver_all(pairing_gen).await;
        });
    }

    /* origin, pairing generation and transport are read as one value */
    fn pinned_for(&self, record: &StoredSend, pairing_gen: u64) -> Option<Pinned> {
        let state = self.lock();
        let same = state.pairing_gen == pairing_gen
            && state.pairing.as_ref().is_some_and(|pairing| {
                pairing.origin == record.origin && pairing.pairing_id == record.pairing_id
            });

        Some(Pinned {
            transport: state.transport.clone().filter(|_| same)?,
            epoch: state.epoch,
        })
    }

    async fn deliver_all(self: Arc<Self>, pairing_gen: u64) {
        loop {
            let fits = |record: &StoredSend| self.pinned_for(record, pairing_gen).is_some();

            match self.outbox.next_deliver(fits) {
                Some(record) => {
                    if !self.deliver(record, pairing_gen).await {
                        tokio::time::sleep(STORE_BACKOFF).await;
                    }
                }
                None => {
                    let idle = || self.outbox.next_deliver(fits).is_none();

                    if self.deliveries().release_if(pairing_gen, idle) {
                        return;
                    }
                }
            }
        }
    }

    /* false: the outbox could not be written, so the loop waits before it looks again */
    async fn deliver(self: &Arc<Self>, record: StoredSend, pairing_gen: u64) -> bool {
        let Ok(chat) = conversation_id(&record.conversation_id) else {
            return self.give_up(&record);
        };
        let (id, epoch) = (record.id(), AtomicU64::new(0));
        let outcome = retry_while(
            || {
                let mut pinned = None;

                self.outbox.admit(&id, record.attempt, |each| {
                    pinned = self.pinned_for(each, pairing_gen);
                    pinned.is_some()
                })?;

                pinned
            },
            |pinned: Pinned| {
                epoch.store(pinned.epoch, Ordering::Relaxed);

                let command = record.command.clone();
                let outbox = &self.outbox;
                let id = &id;

                async move {
                    let sent = writes::submit_command(&pinned, chat, &command).await;

                    outbox.end_attempt(id);

                    sent
                }
            },
            |ms| tokio::time::sleep(Duration::from_millis(ms)),
        )
        .await;

        match outcome {
            Some(RetryOutcome::Ok(reply)) => self.acknowledged(&record, reply.status),
            Some(RetryOutcome::Unauthorized) => {
                self.unpaired_if(epoch.load(Ordering::Relaxed));

                true
            }
            Some(RetryOutcome::Exhausted(failure)) => {
                tracing::debug!(class = failure.class(), "send not confirmed");

                /* a reconnect during the attempts earns one more round */
                if self.deliveries().take_rewake() {
                    return true;
                }

                self.give_up(&record)
            }
            Some(RetryOutcome::Failed(failure)) => {
                tracing::debug!(class = failure.class(), "send refused");

                self.give_up(&record)
            }
            None => true,
        }
    }

    /* only the delivery that still owns the record may delete it */
    fn acknowledged(self: &Arc<Self>, record: &StoredSend, status: CommandStatus) -> bool {
        match self
            .outbox
            .remove_if(&record.id(), Phase::Deliver, record.attempt)
        {
            Ok(true) => {
                self.set_pending(record, send_state(status));
                self.request_refresh(0);

                true
            }
            Ok(false) => {
                self.reload_chat(&record.conversation_id);

                true
            }
            Err(error) => {
                tracing::warn!(class = error.class(), "could not update the outbox");

                false
            }
        }
    }

    fn give_up(&self, record: &StoredSend) -> bool {
        match self.outbox.hold(&record.id(), Some(record.attempt)) {
            Ok(held) => {
                if held {
                    self.set_pending(record, SendState::Unconfirmed);
                }

                true
            }
            Err(error) => {
                tracing::warn!(class = error.class(), "could not update the outbox");

                false
            }
        }
    }

    /* a sync shows the server holds these, so the phone stops keeping them */
    pub fn release_seen(&self, seen: &[String]) {
        if seen.is_empty() {
            return;
        }

        if let Err(error) = self.outbox.remove_seen(seen) {
            tracing::warn!(class = error.class(), "could not update the outbox");
        }
    }

    fn reload_chat(&self, chat: &str) {
        self.live_chats()
            .iter()
            .filter(|ctx| ctx.id == chat)
            .for_each(|ctx| ctx.reload());
    }
}
