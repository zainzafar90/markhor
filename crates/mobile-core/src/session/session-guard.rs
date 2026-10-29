use std::sync::Arc;

use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::{Session, stale_pairing};
use crate::session::session_pinned::Pinned;
use crate::wire::wire_result::{ApiResult, into_core};
use crate::wire::wire_scrub::scrub;

impl Session {
    pub fn scrubbed(&self, error: CoreError) -> CoreError {
        let token = self.lock().pairing.as_ref().and_then(|p| p.token.clone());

        scrub(error, &[token.as_deref().unwrap_or_default()])
    }

    pub fn guard<T>(
        self: &Arc<Self>,
        pinned: &Pinned,
        result: ApiResult<T>,
    ) -> Result<T, CoreError> {
        if !self.is_current(pinned) {
            return Err(stale_pairing());
        }

        match result {
            Ok(value) => Ok(value),
            Err(failure) if failure.is_unauthorized() => {
                if self.unpaired_if(pinned.epoch) {
                    return Err(CoreError::Unpaired);
                }

                Err(stale_pairing())
            }
            Err(failure) => Err(self.scrubbed(into_core(failure))),
        }
    }
}
