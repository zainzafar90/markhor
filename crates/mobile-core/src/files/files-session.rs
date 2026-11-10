use std::sync::Arc;

use crate::ffi::ffi_error::CoreError;
use crate::files::files_path::{file_path, folder_path};
use crate::files::files_view::{FileView, FolderView, file_view, folder_view};
use crate::files::files_wire::{file, files};
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;

impl Session {
    pub async fn chat_folder(
        self: &Arc<Self>,
        chat: &str,
        folder: &str,
        ticket: Option<&str>,
    ) -> Result<FolderView, CoreError> {
        let id = conversation_id(chat)?;
        let folder = folder_path(folder)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let listing = self.guard(&transport, files(&transport, id).await)?;

        folder_view(listing, &folder)
    }

    pub async fn chat_file(
        self: &Arc<Self>,
        chat: &str,
        path: &str,
        ticket: Option<&str>,
    ) -> Result<FileView, CoreError> {
        let id = conversation_id(chat)?;
        let path = file_path(path)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let text = self.guard(&transport, file(&transport, id, &path).await)?;

        Ok(file_view(text))
    }
}
