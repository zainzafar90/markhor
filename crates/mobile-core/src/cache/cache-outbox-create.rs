use crate::cache::cache_outbox::{OutboxStore, Phase, StoredSend};
use crate::ffi::ffi_error::CoreError;

/* uncreated: Deliver and idle, or Held after tries */
impl OutboxStore {
    /* not being created now; nothing is marked */
    pub fn wants_create(&self, mut fits: impl FnMut(&StoredSend) -> bool) -> bool {
        let mut state = self.lock();

        self.items(&mut state)
            .is_ok_and(|items| items.iter().any(|each| createable(each) && fits(each)))
    }

    /* chats with a record a worker could take; nothing is marked */
    pub fn chats_with_work(&self, mut fits: impl FnMut(&StoredSend) -> bool) -> Vec<String> {
        let mut state = self.lock();
        let mut chats: Vec<String> = Vec::new();

        let Ok(items) = self.items(&mut state) else {
            return chats;
        };

        for each in items.iter() {
            let work = createable(each) || (each.create.is_none() && each.phase == Phase::Deliver);

            if work && fits(each) && !chats.contains(&each.conversation_id) {
                chats.push(each.conversation_id.clone());
            }
        }

        chats
    }

    /* this caller alone runs it until end_attempt */
    pub fn claim_create(
        &self,
        id: Option<&str>,
        mut fits: impl FnMut(&StoredSend) -> bool,
    ) -> Option<StoredSend> {
        let mut state = self.lock();
        let admitted = state.generation;
        let found =
            self.items(&mut state).ok()?.iter_mut().find(|each| {
                createable(each) && id.is_none_or(|id| each.id() == id) && fits(each)
            })?;

        found.in_flight = true;
        found.admitted = admitted;

        Some(found.clone())
    }

    /* Held intent is retaken with a new token */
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
        let Some(found) = next.iter_mut().find(|each| {
            each.id() == id && each.create.is_some() && !each.in_flight && !each.discarding
        }) else {
            return Ok(None);
        };

        if found.phase == Phase::Held {
            found.phase = Phase::Deliver;
            found.stalled = false;
            found.attempt = fresh;
        }

        found.in_flight = true;
        found.admitted = generation;

        let claimed = found.clone();

        self.publish(&mut state, next)?;
        state.attempts = state.attempts.max(fresh);

        Ok(Some(claimed))
    }

    /* false: record or admission changed */
    pub fn confirm_create(&self, seen: &StoredSend) -> Result<bool, CoreError> {
        let mut state = self.lock();
        let generation = state.generation;
        let mut next = self.items(&mut state)?.clone();
        let Some(found) = next.iter_mut().find(|each| {
            each.id() == seen.id()
                && each.attempt == seen.attempt
                && each.create.is_some()
                && generation == seen.admitted
        }) else {
            return Ok(false);
        };

        found.create = None;
        found.in_flight = false;
        self.publish(&mut state, next)?;

        Ok(true)
    }

    /* held after unconfirmed tries; reconnect may reopen */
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

    /* stalled creates deliver again; true if any moved */
    pub fn reopen_stalled(&self, pairing_id: &str) -> Result<bool, CoreError> {
        let mut state = self.lock();
        let mut next = self.items(&mut state)?.clone();
        let mut fresh = state.attempts;

        for each in next.iter_mut().filter(|each| {
            each.stalled
                && each.phase == Phase::Held
                && !each.discarding
                && each.belongs_to(pairing_id)
        }) {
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

    /* delete only on same attempt and admission */
    pub fn remove_intent(&self, seen: &StoredSend) -> Result<bool, CoreError> {
        let mut state = self.lock();
        let generation = state.generation;
        let mut next = self.items(&mut state)?.clone();
        let before = next.len();

        next.retain(|each| {
            !(each.id() == seen.id()
                && each.phase == Phase::Deliver
                && each.attempt == seen.attempt
                && generation == seen.admitted)
        });

        if next.len() == before {
            return Ok(false);
        }

        self.publish(&mut state, next)?;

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
