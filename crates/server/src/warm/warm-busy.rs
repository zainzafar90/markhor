use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;
use crate::sync::poison_lock::lock;
use crate::warm::chats::{BUSY_LAUNCH_CHANGE, BUSY_MOVE, WarmChats};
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

    pub fn fingerprint_in_place(&self, fingerprint: &WarmFingerprint) -> bool {
        self.adapters
            .get(fingerprint.harness())
            .is_some_and(|adapter| {
                adapter
                    .capabilities_for(fingerprint.acp_agent())
                    .model_in_place
            })
    }

    pub(super) fn refuse_busy_launch_change(
        &self,
        conversation_id: ConversationId,
        fingerprint: &WarmFingerprint,
    ) -> Result<(), &'static str> {
        let in_place = self.fingerprint_in_place(fingerprint);
        let incompatible = self
            .busy_parked(conversation_id)
            .is_some_and(|entry| !can_reuse(Some(&entry), fingerprint, in_place));

        match incompatible {
            true => Err(BUSY_LAUNCH_CHANGE),
            false => Ok(()),
        }
    }

    /* a move would end the parked agent's background work */
    pub fn refuse_busy_move(&self, conversation_id: ConversationId) -> Result<(), OpError> {
        match self.busy_parked(conversation_id) {
            Some(_) => Err(OpError::rejected(ErrorCode::RunActive, BUSY_MOVE)),
            None => Ok(()),
        }
    }
}
