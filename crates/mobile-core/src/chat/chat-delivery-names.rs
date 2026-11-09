use std::str::FromStr;
use std::sync::Arc;

use markhor_contract::ids::AttachmentId;
use uuid::Uuid;

use crate::cache::cache_outbox::{StoredFile, StoredSend};
use crate::session::session_core::{Pinned, Session};
use crate::wire::wire_api_chat as api;

impl Session {
    /* the server kept each upload's name; ask for what a relaunch lost */
    pub(crate) async fn name_files(self: &Arc<Self>, record: &StoredSend, pinned: &Pinned) {
        if !record.files.iter().any(StoredFile::is_unnamed) {
            return;
        }

        let mut files = record.files.clone();
        let mut found = false;

        for file in files.iter_mut().filter(|file| file.is_unnamed()) {
            if let Some(named) = named(pinned, &file.attachment_id).await {
                *file = named;
                found = true;
            }
        }

        if !found {
            return;
        }

        match self.outbox.set_files(&record.id(), files.clone()) {
            Ok(true) => self
                .live_chats()
                .iter()
                .filter(|ctx| ctx.id == record.conversation_id)
                .for_each(|ctx| ctx.pending_files(&record.id(), files.clone())),
            Ok(false) => {}
            Err(error) => tracing::warn!(class = error.class(), "could not save file names"),
        }
    }
}

/* a failed lookup leaves the name unknown, never wrong */
async fn named(pinned: &Pinned, id: &str) -> Option<StoredFile> {
    let id = AttachmentId(Uuid::from_str(id).ok()?);

    match api::attachment_status(pinned, id).await {
        Ok(status) => Some(StoredFile::from_status(&status)),
        Err(failure) => {
            tracing::debug!(class = failure.class(), "could not read a file name");

            None
        }
    }
}
