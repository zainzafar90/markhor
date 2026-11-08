use std::sync::Arc;

use markhor_contract::reply::ErrorCode;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live_discard::CHECK_FAILED;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::wire::wire_api_writes as writes;

impl ChatCtx {
    /* a create that timed out may still have landed */
    pub(crate) async fn discard_uncreated(
        self: &Arc<Self>,
        id: &str,
        attempt: u64,
    ) -> Result<(), CoreError> {
        let held = self.held_state(id);

        if held == SendState::Unconfirmed {
            self.archive_if_created().await?;
        }

        self.drop_uncreated(id, attempt, held)
    }

    /* archived or absent; anything else keeps the record */
    async fn archive_if_created(&self) -> Result<(), CoreError> {
        let (transport, chat) = (self.pinned()?, self.chat_id()?);
        let result = writes::archive_chat(&transport, chat).await;

        self.fence()?;

        match result {
            Err(failure) if failure.code() == Some(ErrorCode::NotFound) => Ok(()),
            other => {
                self.session
                    .guard(&transport, other)
                    .map(|_| ())
                    .map_err(|error| match error {
                        CoreError::Unpaired => error,
                        _ => CoreError::invalid(CHECK_FAILED),
                    })
            }
        }
    }
}
