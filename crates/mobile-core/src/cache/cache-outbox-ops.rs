use crate::cache::cache_outbox::{OutboxStore, Phase, StoredSend};
use crate::ffi::ffi_error::CoreError;

/* each change is one step under the lock, so admission and Stop cannot interleave */
impl OutboxStore {
    /* the oldest Deliver record `fits` accepts; nothing is marked */
    pub fn next_deliver(&self, mut fits: impl FnMut(&StoredSend) -> bool) -> Option<StoredSend> {
        let mut state = self.lock();

        self.items(&mut state)
            .ok()?
            .iter()
            .find(|each| each.phase == Phase::Deliver && each.create.is_none() && fits(each))
            .cloned()
    }

    /* the record is still Deliver under this attempt token: a request may go out */
    pub fn admit(
        &self,
        id: &str,
        attempt: u64,
        mut fits: impl FnMut(&StoredSend) -> bool,
    ) -> Option<StoredSend> {
        let mut state = self.lock();
        let found = self.items(&mut state).ok()?.iter_mut().find(|each| {
            each.phase == Phase::Deliver
                && each.create.is_none()
                && each.attempt == attempt
                && each.id() == id
        })?;

        if !fits(found) {
            return None;
        }

        found.in_flight = true;

        Some(found.clone())
    }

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

    pub fn end_attempt(&self, id: &str) {
        let mut state = self.lock();

        if let Ok(items) = self.items(&mut state)
            && let Some(found) = items.iter_mut().find(|each| each.id() == id)
        {
            found.in_flight = false;
        }
    }

    /* the guarded delete: only the phase and attempt that were seen */
    pub fn remove_if(&self, id: &str, phase: Phase, attempt: u64) -> Result<bool, CoreError> {
        let mut state = self.lock();
        let mut next = self.items(&mut state)?.clone();
        let before = next.len();

        next.retain(|each| !(each.id() == id && each.phase == phase && each.attempt == attempt));

        if next.len() == before {
            return Ok(false);
        }

        self.publish(&mut state, next)?;

        Ok(true)
    }

    /* the server holds these now, so the phone stops keeping them; bindings stay */
    pub fn remove_seen(&self, seen: &[String]) -> Result<(), CoreError> {
        let mut state = self.lock();
        let mut next = self.items(&mut state)?.clone();
        let before = next.len();

        next.retain(|each| each.replaced_by.is_some() || !seen.contains(&each.id()));

        if next.len() == before {
            return Ok(());
        }

        self.publish(&mut state, next)
    }

    /* Deliver to Held, for the attempt that gave up or for the user's Stop */
    pub fn hold(&self, id: &str, attempt: Option<u64>) -> Result<bool, CoreError> {
        self.move_phase(id, Phase::Deliver, attempt, Phase::Held, None)
    }

    /* Held to Deliver under a new token; a record already delivering stays so */
    pub fn retry(&self, id: &str, pairing_id: &str) -> Result<bool, CoreError> {
        if self.move_phase(id, Phase::Held, None, Phase::Deliver, Some(pairing_id))? {
            return Ok(true);
        }

        let mut state = self.lock();

        Ok(self
            .items(&mut state)?
            .iter()
            .any(|each| each.id() == id && each.phase == Phase::Deliver))
    }

    /* the token to discard under; a request still out means the sync would be too early */
    pub fn begin_discard(&self, id: &str) -> Result<u64, CoreError> {
        let mut state = self.lock();
        let found = self
            .items(&mut state)?
            .iter()
            .find(|each| each.id() == id && each.phase == Phase::Held)
            .ok_or(CoreError::NotPending)?;

        if found.in_flight {
            return Err(CoreError::invalid("It is still sending. Try again soon."));
        }

        Ok(found.attempt)
    }

    fn move_phase(
        &self,
        id: &str,
        from: Phase,
        attempt: Option<u64>,
        to: Phase,
        stamp: Option<&str>,
    ) -> Result<bool, CoreError> {
        let mut state = self.lock();
        let mut next = self.items(&mut state)?.clone();
        let fresh = state.attempts + 1;
        let Some(found) = next.iter_mut().find(|each| {
            each.id() == id && each.phase == from && attempt.is_none_or(|a| a == each.attempt)
        }) else {
            return Ok(false);
        };

        found.phase = to;

        /* the user's retry adopts a record from before pairing ids */
        if let Some(pairing_id) = stamp.filter(|_| found.pairing_id.is_empty()) {
            found.pairing_id = pairing_id.to_owned();
        }

        if to == Phase::Deliver {
            found.attempt = fresh;
        }

        self.publish(&mut state, next)?;
        state.attempts = state.attempts.max(fresh);

        Ok(true)
    }
}

fn createable(each: &StoredSend) -> bool {
    each.phase == Phase::Deliver && each.create.is_some() && !each.in_flight
}
