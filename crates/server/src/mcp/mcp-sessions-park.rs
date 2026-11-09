use markhor_contract::ids::{ConversationId, RunId};

use super::{Held, McpSessions};
use crate::access::device_token::sha256_hex;
use crate::sync::poison_lock::lock;

impl McpSessions {
    /* agent stays warm; token outlives the run */
    pub fn park_chat(&self, conversation_id: ConversationId) {
        for held in lock(&self.inner.sessions).values_mut() {
            held.parked |= held.scope.conversation_id == conversation_id;
        }
    }

    /* warm agent gone; its token goes too */
    pub fn revoke_parked(&self, conversation_id: ConversationId) {
        lock(&self.inner.sessions)
            .retain(|_, held| !(held.parked && held.scope.conversation_id == conversation_id));
    }

    /* tools-on turn reuses only token-holding agents */
    pub fn has_parked(&self, conversation_id: ConversationId) -> bool {
        lock(&self.inner.sessions)
            .values()
            .any(|held| self.adoptable(held, conversation_id))
    }

    /* before prompt; stays parked so cold start revokes */
    pub fn rebind_parked(&self, conversation_id: ConversationId, run_id: RunId) {
        let mut sessions = lock(&self.inner.sessions);

        for held in sessions
            .values_mut()
            .filter(|held| self.adoptable(held, conversation_id))
        {
            held.scope.run_id = run_id;
        }
    }

    /* reused agent keeps its token; same chat only */
    pub fn adopt_parked(
        &self,
        conversation_id: ConversationId,
        run_id: RunId,
        minted: &str,
    ) -> bool {
        let mut sessions = lock(&self.inner.sessions);
        let found = sessions
            .values_mut()
            .find(|held| self.adoptable(held, conversation_id));
        let Some(held) = found else {
            return false;
        };

        held.scope.run_id = run_id;
        held.parked = false;
        sessions.remove(&sha256_hex(minted));

        true
    }

    fn adoptable(&self, held: &Held, conversation_id: ConversationId) -> bool {
        held.parked && held.scope.conversation_id == conversation_id && self.is_current(held.scope)
    }
}
