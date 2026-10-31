use std::sync::Arc;

use markhor_contract::ids::{CommandId, ConversationId};

use crate::cache::cache_outbox::{Phase, StoredSend};
use crate::ffi::ffi_records::ChangeScope;
use crate::ffi::ffi_records_inbox::{CardStatus, InboxCard, InboxSnapshot};
use crate::inbox::inbox_agent::agent_kind;
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_intent::{CreateFail, Facts};
use crate::session::session_clock::now_ms;
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;

const TITLE_CHARS: usize = 80;
const UNSENT: &str = "Not sent. Open it to retry or discard.";

fn title_of(text: &str) -> String {
    let line = text.lines().map(str::trim).find(|each| !each.is_empty());

    line.map_or_else(
        || "Attachment".to_owned(),
        |each| each.chars().take(TITLE_CHARS).collect(),
    )
}

pub(crate) fn request_of(record: &StoredSend) -> Option<NewChat> {
    let body = record.create.as_ref()?;

    Some(NewChat {
        project: body.project_id,
        harness: body.harness?,
        text: record.command.text.clone(),
        attachments: record.command.attachments.clone(),
    })
}

fn card_of(record: &StoredSend, harness: markhor_contract::harness::Harness) -> InboxCard {
    InboxCard {
        id: record.conversation_id.clone(),
        title: title_of(&record.command.text),
        project_id: record
            .create
            .as_ref()
            .and_then(|body| body.project_id)
            .map(|id| id.to_string()),
        project_name: None,
        agent: agent_kind(harness),
        status: CardStatus::Failed,
        steps_done: 0,
        steps_total: 0,
        active_at_ms: now_ms(),
        waiting_since_ms: None,
        ask: None,
        fail_reason: Some(UNSENT.to_owned()),
        changes: None,
        unread: true,
        pinned: false,
    }
}

impl Session {
    pub(crate) fn uncreated(&self) -> Vec<StoredSend> {
        let (origin, pairing_id) = match self.lock().pairing.as_ref() {
            Some(pairing) => (pairing.origin.clone(), pairing.pairing_id.clone()),
            None => return Vec::new(),
        };

        match self.outbox.shown(&origin, &pairing_id) {
            Ok(all) => all
                .into_iter()
                .filter(|each| each.create.is_some())
                .collect(),
            Err(error) => {
                tracing::warn!(class = error.class(), "could not read the outbox");

                Vec::new()
            }
        }
    }

    /* a first message that never reached the server must stay visible */
    pub fn inbox_snapshot(&self) -> InboxSnapshot {
        let mut snapshot = self.lock().snapshot(now_ms());
        let mut unsent: Vec<InboxCard> = self
            .uncreated()
            .iter()
            .filter(|each| each.phase == Phase::Held)
            .filter_map(|each| Some(card_of(each, each.create.as_ref()?.harness?)))
            .collect();

        unsent.append(&mut snapshot.cards);
        snapshot.cards = unsent;

        snapshot
    }

    pub(crate) fn notify_unsent(&self) {
        self.notifier.notify(ChangeScope::Inbox);
    }

    /* the same request typed again reuses the saved ids, even after a restart */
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
            CreateFail::Failed(_) => self.drop_intent(record),
            /* the sheet showed the failure; only the user resends */
            CreateFail::Exhausted(_) => {
                self.outbox.end_attempt(&record.id());
                self.give_up(record);
                self.wake_delivery();
            }
            CreateFail::Stale | CreateFail::Unpaired => self.release_attempt(record),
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

    /* a reconnect or a launch: creates the user never saw fail */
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
