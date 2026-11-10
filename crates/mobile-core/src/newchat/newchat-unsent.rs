use std::sync::{Arc, PoisonError};

use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId};

use crate::cache::cache_outbox::{Phase, StoredSend};
use crate::ffi::ffi_records::ChangeScope;
use crate::ffi::ffi_records_inbox::{InboxCard, InboxSnapshot};
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_intent::{CreateFail, Facts};
use crate::newchat::newchat_unsent_cards::{card_of, merge_unsent, note_held};
use crate::session::session_clock::now_ms;
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;

pub(crate) fn request_of(record: &StoredSend) -> Option<NewChat> {
    let body = record.create.as_ref()?;

    Some(NewChat {
        project: body.project_id,
        harness: body.harness?,
        acp_agent: body.acp_agent.clone(),
        text: record.command.text.clone(),
        attachments: record.command.attachments.clone(),
        model: record.command.settings.model.clone(),
        base: body.base.clone(),
        ticket: None,
    })
}

/* older sends without a harness show as generic */
fn recovery_harness(record: &StoredSend) -> Harness {
    record
        .create
        .as_ref()
        .and_then(|body| body.harness)
        .or(record.harness)
        .unwrap_or(Harness::Acp)
}

impl Session {
    fn saved_sends(&self) -> Vec<StoredSend> {
        let (origin, pairing_id) = match self.lock().pairing.as_ref() {
            Some(pairing) => (pairing.origin.clone(), pairing.pairing_id.clone()),
            None => return Vec::new(),
        };

        self.outbox
            .shown(&origin, &pairing_id)
            .unwrap_or_else(|error| {
                tracing::warn!(class = error.class(), "could not read the outbox");

                Vec::new()
            })
    }

    pub(crate) fn uncreated(&self) -> Vec<StoredSend> {
        let mut saved = self.saved_sends();

        saved.retain(|each| each.create.is_some());
        saved
    }

    /* unsent first messages must stay visible */
    pub fn inbox_snapshot(&self) -> InboxSnapshot {
        let saved = self.saved_sends();
        let (mut snapshot, unsent) = {
            let mut state = self.lock();
            let unsent = saved
                .iter()
                .filter(|each| each.phase == Phase::Held)
                .filter(|each| each.create.is_some() || state.chat(&each.conversation_id).is_none())
                .map(|each| card_of(each, recovery_harness(each)))
                .collect::<Vec<InboxCard>>();

            (state.snapshot(now_ms()), unsent)
        };

        note_held(&mut snapshot.cards, &saved);
        note_held(&mut snapshot.shelf, &saved);
        merge_unsent(&mut snapshot.cards, unsent);

        snapshot
    }

    pub(crate) fn notify_unsent(&self) {
        self.notifier.notify(ChangeScope::Inbox);
    }

    /* same request reuses saved ids, even after restart */
    pub(crate) fn saved_ids(
        &self,
        facts: &Facts,
        key: &str,
    ) -> Option<(ConversationId, CommandId)> {
        let record = self
            .uncreated()
            .into_iter()
            .find(|each| request_of(each).is_some_and(|req| req.key(&facts.pairing_id) == key))?;

        Some((
            conversation_id(&record.conversation_id).ok()?,
            record.command.command_id,
        ))
    }

    /* only a current refusal drops the intent */
    pub(crate) fn settle_failed_create(self: &Arc<Self>, record: &StoredSend, fail: &CreateFail) {
        match fail {
            CreateFail::Failed(_) => {
                self.release_claim(record);
                self.drop_intent(record);
            }
            /* only the user resends after the failure */
            CreateFail::Exhausted(_) => {
                self.outbox.end_attempt(&record.id());
                self.give_up(record);
                self.wake_delivery();
            }
            CreateFail::Stale | CreateFail::Unpaired => self.release_attempt(record),
        }
    }

    fn release_claim(&self, record: &StoredSend) {
        if let Ok(chat) = conversation_id(&record.conversation_id) {
            self.new_chat
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .release_claim(chat);
        }
    }

    /* a stale refusal deletes nothing */
    pub(crate) fn drop_intent(self: &Arc<Self>, record: &StoredSend) {
        match self.outbox.remove_intent(record) {
            Ok(true) => {}
            Ok(false) => self.release_attempt(record),
            Err(error) => {
                tracing::warn!(class = error.class(), "could not drop a new chat intent");
                self.release_attempt(record);
            }
        }
    }

    /* a Deliver record gets its worker back */
    pub(crate) fn release_attempt(self: &Arc<Self>, record: &StoredSend) {
        if self.outbox.end_attempt(&record.id()) {
            self.wake_delivery();
        }
    }

    /* reopens creates the user never saw fail */
    pub(crate) fn reopen_stalled(&self) {
        let Some(pairing_id) = self
            .lock()
            .pairing
            .as_ref()
            .map(|each| each.pairing_id.clone())
        else {
            return;
        };

        match self.outbox.reopen_stalled(&pairing_id) {
            Ok(true) => self.notify_unsent(),
            Ok(false) => {}
            Err(error) => tracing::warn!(class = error.class(), "could not update the outbox"),
        }
    }
}
