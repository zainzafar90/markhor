use std::collections::HashSet;

use super::SlotAccess;

impl SlotAccess {
    /* the host (no owner) is never dropped */
    pub fn drop_unknown(&self, known: &HashSet<String>) -> usize {
        let mut state = self.locked();
        let before = state.sessions.len();
        let kept = |owner: &Option<String>| owner.as_ref().is_none_or(|id| known.contains(id));

        state.sessions.retain(|_, live| kept(&live.session.owner));
        state
            .tickets
            .retain(|_, pending| kept(&pending.grant.owner));

        before - state.sessions.len()
    }

    /* drops one owner's access; true when nobody else still holds any */
    pub fn release(&self, owner: Option<&str>) -> bool {
        let mut state = self.locked();
        let theirs = |held: &Option<String>| held.as_deref() == owner;

        state
            .sessions
            .retain(|_, live| !theirs(&live.session.owner));
        state
            .tickets
            .retain(|_, pending| !theirs(&pending.grant.owner));

        state.sessions.is_empty() && state.tickets.is_empty()
    }

    pub fn has_owners(&self) -> bool {
        let state = self.locked();

        state
            .sessions
            .values()
            .any(|live| live.session.owner.is_some())
            || state
                .tickets
                .values()
                .any(|each| each.grant.owner.is_some())
    }

    pub fn clear(&self) {
        let mut state = self.locked();

        state.tickets.clear();
        state.sessions.clear();
    }
}
