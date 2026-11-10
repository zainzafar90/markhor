use std::sync::Arc;

use crate::diff::diff_view::{DiffView, diff_view};
use crate::diff::diff_wire::diff;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;

impl Session {
    pub async fn chat_diff(
        self: &Arc<Self>,
        chat: &str,
        ticket: Option<&str>,
    ) -> Result<DiffView, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let reply = self.guard(&transport, diff(&transport, id).await)?;

        Ok(diff_view(reply))
    }
}
