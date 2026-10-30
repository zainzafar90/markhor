use crate::cache::cache_outbox::{OutboxStore, Phase, StoredSend};
use crate::ffi::ffi_error::CoreError;

/* an uncreated first message: Deliver and idle, or Held after unconfirmed tries */
impl OutboxStore {
    /* a new chat still to create, not being created now; nothing is marked */
    pub fn wants_create(&self, mut fits: impl FnMut(&StoredSend) -> bool) -> bool {
        let mut state = self.lock();

        self.items(&mut state)
            .is_ok_and(|items| items.iter().any(|each| createable(each) && fits(each)))
    }

    /* the create attempt starts: this caller alone may run it until end_attempt */
    pub fn claim_create(
        &self,
        id: Option<&str>,
        mut fits: impl FnMut(&StoredSend) -> bool,
    ) -> Option<StoredSend> {
        let mut state = self.lock();
        let found =
            self.items(&mut state).ok()?.iter_mut().find(|each| {
                createable(each) && id.is_none_or(|id| each.id() == id) && fits(each)
            })?;

        found.in_flight = true;

        Some(found.clone())
    }

    /* the user starts the same chat again: a Held intent is taken back with a new token */
    pub fn reclaim_create(
        &self,
        id: &str,
        generation: u64,
    ) -> Result<Option<StoredSend>, CoreError> {
        let mut state = self.lock();

        if state.generation != generation {
            return Err(CoreError::Unpaired);
        }

        let mut next = self.items(&mut state)?.clone();
        let fresh = state.attempts + 1;
        let Some(found) = next
            .iter_mut()
            .find(|each| each.id() == id && each.create.is_some() && !each.in_flight)
        else {
            return Ok(None);
        };

        if found.phase == Phase::Held {
            found.phase = Phase::Deliver;
            found.stalled = false;
            found.attempt = fresh;
        }

        found.in_flight = true;

        let claimed = found.clone();

        self.publish(&mut state, next)?;
        state.attempts = state.attempts.max(fresh);

        Ok(Some(claimed))
    }

    /* the server holds the chat: the send may go. false: the record is gone or changed */
    pub fn confirm_create(&self, id: &str, attempt: u64) -> Result<bool, CoreError> {
        let mut state = self.lock();
        let mut next = self.items(&mut state)?.clone();
        let Some(found) = next
            .iter_mut()
            .find(|each| each.id() == id && each.attempt == attempt && each.create.is_some())
        else {
            return Ok(false);
        };

        found.create = None;
        found.in_flight = false;
        self.publish(&mut state, next)?;

        Ok(true)
    }

    /* unconfirmed after every try: held, and a reconnect may reopen a create */
    pub fn hold_unconfirmed(&self, id: &str, attempt: u64) -> Result<bool, CoreError> {
        let mut state = self.lock();
        let mut next = self.items(&mut state)?.clone();
        let Some(found) = next.iter_mut().find(|each| {
            each.id() == id && each.phase == Phase::Deliver && each.attempt == attempt
        }) else {
            return Ok(false);
        };

        found.phase = Phase::Held;
        found.stalled = found.create.is_some();
        found.in_flight = false;
        self.publish(&mut state, next)?;

        Ok(true)
    }

    /* a reconnect: stalled creates of this pairing deliver again; true if any moved */
    pub fn reopen_stalled(&self, pairing_id: &str) -> Result<bool, CoreError> {
        let mut state = self.lock();
        let mut next = self.items(&mut state)?.clone();
        let mut fresh = state.attempts;

        for each in next
            .iter_mut()
            .filter(|each| each.stalled && each.phase == Phase::Held && each.belongs_to(pairing_id))
        {
            fresh += 1;
            each.phase = Phase::Deliver;
            each.stalled = false;
            each.attempt = fresh;
        }

        if fresh == state.attempts {
            return Ok(false);
        }

        self.publish(&mut state, next)?;
        state.attempts = fresh;

        Ok(true)
    }

    pub fn is_uncreated(&self, id: &str) -> bool {
        let mut state = self.lock();

        self.items(&mut state).is_ok_and(|items| {
            items
                .iter()
                .any(|each| each.id() == id && each.create.is_some())
        })
    }
}

fn createable(each: &StoredSend) -> bool {
    each.phase == Phase::Deliver && each.create.is_some() && !each.in_flight
}
