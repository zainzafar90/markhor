use std::sync::Arc;

use markhor_contract::git::{DiffFile, DiffPatch};

use crate::artifacts::artifacts_changed::ChangedFile;
use crate::diff::diff_view::state_of;
use crate::diff::diff_wire::diff;
use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;

/* counts only for a text patch */
pub fn changed_file(file: DiffFile) -> ChangedFile {
    let counted = matches!(file.patch, DiffPatch::Text { .. });

    ChangedFile {
        path: file.path,
        state: state_of(file.status),
        additions: file.additions.filter(|_| counted),
        deletions: file.deletions.filter(|_| counted),
    }
}

impl Session {
    pub async fn chat_changed_files(
        self: &Arc<Self>,
        chat: &str,
        ticket: Option<&str>,
    ) -> Result<Vec<ChangedFile>, CoreError> {
        let id = conversation_id(chat)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let reply = self.guard(&transport, diff(&transport, id).await)?;

        Ok(reply.files.into_iter().map(changed_file).collect())
    }
}

#[uniffi::export]
impl MarkhorClient {
    /* the chat diff's files, without patch lines */
    pub async fn chat_changed_files(
        &self,
        conversation_id: String,
        ticket: Option<String>,
    ) -> Result<Vec<ChangedFile>, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .chat_changed_files(&conversation_id, ticket.as_deref())
                .await
        })
        .await
    }
}
