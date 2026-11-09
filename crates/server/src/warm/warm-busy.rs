use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;

use crate::sync::poison_lock::lock;
use crate::warm::chats::{BUSY_LAUNCH_CHANGE, WarmChats};
use crate::warm::policy::{WarmEntry, WarmFingerprint, can_reuse};

impl WarmChats {
    /* the parked agent's adapter knows its work */
    pub fn busy_parked(&self, conversation_id: ConversationId) -> Option<WarmEntry> {
        let entry = lock(&self.entries).get(&conversation_id).cloned()?;
        let busy = self
            .adapters
            .get(entry.fingerprint.harness())
            .and_then(|adapter| adapter.warm_activity(conversation_id))
            .is_some_and(|activity| activity.busy);

        busy.then_some(entry)
    }

    pub fn applies_live(&self, harness: Harness) -> bool {
        self.adapters
            .get(harness)
            .is_some_and(|adapter| adapter.capabilities().model_in_place)
    }

    pub(super) fn refuse_busy_launch_change(
        &self,
        conversation_id: ConversationId,
        fingerprint: &WarmFingerprint,
    ) -> Result<(), &'static str> {
        let in_place = self
            .adapters
            .get(fingerprint.harness())
            .is_some_and(|adapter| adapter.capabilities().model_in_place);
        let incompatible = self
            .busy_parked(conversation_id)
            .is_some_and(|entry| !can_reuse(Some(&entry), fingerprint, in_place));

        match incompatible {
            true => Err(BUSY_LAUNCH_CHANGE),
            false => Ok(()),
        }
    }
}
