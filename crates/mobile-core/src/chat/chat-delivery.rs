use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, MutexGuard, PoisonError};
use std::time::Duration;

use crate::cache::cache_outbox::StoredSend;
use crate::ffi::ffi_records_chat::SendState;
use crate::session::session_core::{Pinned, Session};
use crate::session::session_deliveries::Deliveries;
use crate::session::session_ids::conversation_id;
use crate::wire::wire_api_writes as writes;
use crate::wire::wire_retry::{RetryOutcome, retry_while};

/* what a delivery was started under; any mismatch stops it */
pub struct Fence {
    pub pairing_gen: u64,
    pub serial: u64,
}

impl Session {
    pub fn deliveries(&self) -> MutexGuard<'_, Deliveries> {
        self.deliveries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /* sends saved before a kill, or left unconfirmed, go again with the same command id */
    pub fn restore_outbox(self: &Arc<Self>) {
        let (origin, pairing_gen) = {
            let state = self.lock();

            (
                state.pairing.as_ref().map(|pairing| pairing.origin.clone()),
                state.pairing_gen,
            )
        };
        let Some(origin) = origin else {
            return;
        };

        match self.outbox.pending(&origin) {
            Ok(items) => items
                .into_iter()
                .filter(|item| {
                    !self
                        .deliveries()
                        .running(&item.command.command_id.to_string())
                })
                .for_each(|item| {
                    self.resume_row(&item);
                    self.run_outbox_item(item, pairing_gen);
                }),
            Err(error) => tracing::warn!(class = error.class(), "could not read the outbox"),
        }
    }

    fn resume_row(&self, item: &StoredSend) {
        let id = item.command.command_id.to_string();

        self.live_chats()
            .iter()
            .filter(|ctx| ctx.id == item.conversation_id)
            .for_each(|ctx| {
                ctx.move_pending(&id, Some(SendState::Unconfirmed), SendState::Sending)
            });
    }

    pub fn run_outbox_item(self: &Arc<Self>, item: StoredSend, pairing_gen: u64) {
        let serial = self
            .deliveries()
            .begin(&item.command.command_id.to_string());
        let fence = Fence {
            pairing_gen,
            serial,
        };
        let session = Arc::clone(self);

        self.handle.spawn(async move {
            session.deliver(item, fence).await;
        });
    }

    /* origin, pairing generation and delivery serial must all still match */
    fn delivery_target(&self, item: &StoredSend, fence: &Fence) -> Option<Pinned> {
        let pinned = {
            let state = self.lock();
            let same = state.pairing_gen == fence.pairing_gen
                && state
                    .pairing
                    .as_ref()
                    .is_some_and(|pairing| pairing.origin == item.origin);

            Pinned {
                transport: state.transport.clone().filter(|_| same)?,
                epoch: state.epoch,
            }
        };

        self.owns_delivery(item, fence).then_some(pinned)
    }

    fn owns_delivery(&self, item: &StoredSend, fence: &Fence) -> bool {
        self.deliveries()
            .holds(&item.command.command_id.to_string(), fence.serial)
    }

    fn paired_for(&self, item: &StoredSend, fence: &Fence) -> bool {
        let state = self.lock();

        state.pairing_gen == fence.pairing_gen
            && state
                .pairing
                .as_ref()
                .is_some_and(|pairing| pairing.origin == item.origin)
    }

    async fn deliver(self: Arc<Self>, item: StoredSend, fence: Fence) {
        if let Ok(chat) = conversation_id(&item.conversation_id) {
            let epoch = AtomicU64::new(0);
            let outcome = retry_while(
                || self.delivery_target(&item, &fence),
                |pinned: Pinned| {
                    epoch.store(pinned.epoch, Ordering::Relaxed);

                    let command = item.command.clone();

                    async move { writes::submit_command(&pinned, chat, &command).await }
                },
                |ms| tokio::time::sleep(Duration::from_millis(ms)),
            )
            .await;

            if let Some(outcome) = outcome.filter(|_| self.paired_for(&item, &fence)) {
                self.settle_delivery(&item, &fence, outcome, epoch.load(Ordering::Relaxed));
            }
        }

        self.deliveries()
            .end(&item.command.command_id.to_string(), fence.serial);
    }

    fn settle_delivery<T>(
        self: &Arc<Self>,
        item: &StoredSend,
        fence: &Fence,
        outcome: RetryOutcome<T>,
        epoch: u64,
    ) {
        let command = item.command.command_id.to_string();

        match outcome {
            RetryOutcome::Ok(_) => {
                self.forget_stored(&command);
                self.set_pending(item, SendState::Sent);
                self.request_refresh(0);
            }
            RetryOutcome::Unauthorized => {
                self.unpaired_if(epoch);
            }
            RetryOutcome::Failed(failure) => {
                tracing::debug!(class = failure.class(), "send rejected");
                self.forget_stored(&command);
                self.set_pending(item, SendState::Failed);
            }
            RetryOutcome::Exhausted(_) if self.owns_delivery(item, fence) => {
                self.set_pending(item, SendState::Unconfirmed);
            }
            RetryOutcome::Exhausted(_) => {}
        }
    }

    pub fn forget_stored(&self, command: &str) {
        if let Err(error) = self.outbox.remove(command) {
            tracing::warn!(class = error.class(), "could not update the outbox");
        }
    }
}
