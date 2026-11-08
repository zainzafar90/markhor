use crate::cache::cache_outbox::{OutboxStore, Phase};
use crate::ffi::ffi_error::CoreError;

impl OutboxStore {
    /* deliver to held; server refused */
    pub fn hold_rejected(&self, id: &str, attempt: u64, reason: &str) -> Result<bool, CoreError> {
        let mut state = self.lock();
        let mut next = self.items(&mut state)?.clone();
        let Some(found) = next.iter_mut().find(|each| {
            each.id() == id && each.phase == Phase::Deliver && each.attempt == attempt
        }) else {
            return Ok(false);
        };

        found.phase = Phase::Held;
        found.stalled = false;
        found.rejected = Some(reason.to_owned());
        self.publish(&mut state, next)?;

        Ok(true)
    }

    pub fn is_rejected(&self, id: &str) -> bool {
        let mut state = self.lock();

        self.items(&mut state).is_ok_and(|all| {
            all.iter()
                .any(|each| each.id() == id && each.rejected.is_some())
        })
    }
}
