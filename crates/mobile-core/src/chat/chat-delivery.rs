use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, MutexGuard, PoisonError};
use std::time::Duration;

use crate::cache::cache_outbox::StoredSend;
use crate::session::session_core::{Pinned, Session};
use crate::session::session_deliveries::Deliveries;
use crate::session::session_ids::conversation_id;
use crate::wire::wire_api_writes as writes;
use crate::wire::wire_retry::{RetryOutcome, retry_while};

const STORE_BACKOFF: Duration = Duration::from_secs(5);

impl Session {
    /* lock order: deliveries, then outbox */
    pub fn deliveries(&self) -> MutexGuard<'_, Deliveries> {
        #[cfg(test)]
        crate::cache::cache_outbox_trace::assert_outbox_free();

        self.deliveries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /* each chat's one worker looks again */
    pub fn wake_delivery(self: &Arc<Self>) {
        let pairing_gen = self.lock().pairing_gen;
        let view = self.view(pairing_gen);
        let chats = self
            .outbox
            .chats_with_work(|record| view.pin(record).is_some());

        for chat in chats {
            let mut deliveries = self.deliveries();

            if !deliveries.claim(pairing_gen, &chat) {
                deliveries.remember_wake(&chat);

                continue;
            }

            drop(deliveries);

            let session = Arc::clone(self);

            self.handle.spawn(async move {
                session.deliver_all(pairing_gen, chat).await;
            });
        }
    }

    async fn deliver_all(self: Arc<Self>, pairing_gen: u64, chat: String) {
        loop {
            /* read the view before the outbox lock */
            let view = self.view(pairing_gen);
            let fits =
                |record: &StoredSend| record.conversation_id == chat && view.pin(record).is_some();

            if let Some(record) = self.outbox.claim_create(None, fits) {
                if !self.view_is_current(&view) {
                    self.outbox.end_attempt(&record.id());

                    continue;
                }

                if !self.drive_create(record, pairing_gen).await {
                    tokio::time::sleep(STORE_BACKOFF).await;
                }

                continue;
            }

            match self.outbox.next_deliver(fits) {
                Some(record) => {
                    if !self.deliver(record, pairing_gen).await {
                        tokio::time::sleep(STORE_BACKOFF).await;
                    }
                }
                None => {
                    let idle = || {
                        self.outbox.next_deliver(fits).is_none() && !self.outbox.wants_create(fits)
                    };

                    if self.deliveries().release_if(pairing_gen, &chat, idle) {
                        return;
                    }
                }
            }
        }
    }

    /* false: outbox unwritable, so the loop waits */
    async fn deliver(self: &Arc<Self>, record: StoredSend, pairing_gen: u64) -> bool {
        let Ok(chat) = conversation_id(&record.conversation_id) else {
            return self.give_up(&record);
        };
        let (id, epoch) = (record.id(), AtomicU64::new(0));
        let outcome = retry_while(
            || {
                let view = self.view(pairing_gen);
                let mut pinned = None;

                self.outbox.admit(&id, record.attempt, |each| {
                    pinned = view.pin(each);
                    pinned.is_some()
                })?;

                if !self.view_is_current(&view) {
                    self.outbox.end_attempt(&id);

                    return None;
                }

                pinned
            },
            |pinned: Pinned| {
                epoch.store(pinned.epoch, Ordering::Relaxed);

                let command = record.command.clone();
                let outbox = &self.outbox;
                let id = &id;
                let record = &record;

                async move {
                    self.name_files(record, &pinned).await;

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
            Some(RetryOutcome::Unauthorized) => self.unpaired_if(epoch.load(Ordering::Relaxed)),
            Some(RetryOutcome::Exhausted(failure)) => {
                tracing::debug!(class = failure.class(), "send not confirmed");

                self.give_up_unless_woken(&record)
            }
            Some(RetryOutcome::Failed(failure)) => {
                tracing::debug!(class = failure.class(), "send refused");

                self.give_up_rejected(&record, &failure)
            }
            None => true,
        }
    }
}
