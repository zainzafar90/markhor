use std::sync::Arc;

use markhor_contract::ids::ConversationId;

use crate::ffi::ffi_error::CoreError;
use crate::files::files_path::file_path;
use crate::pages::pages_records::PageLink;
use crate::pages::pages_url::page_absolute_url;
use crate::pages::pages_wire::{open_page, renew_page};
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;

impl Session {
    fn paired_origin(&self) -> Result<String, CoreError> {
        let state = self.lock();

        state
            .pairing
            .as_ref()
            .map(|pairing| pairing.origin.clone())
            .ok_or(CoreError::Unpaired)
    }

    pub async fn open_page_link(
        self: &Arc<Self>,
        chat: &str,
        path: &str,
        ticket: Option<&str>,
    ) -> Result<PageLink, CoreError> {
        let id = match conversation_id(chat) {
            Err(_) if self.demo => ConversationId::new_v7(),
            parsed => parsed?,
        };
        let path = file_path(path)?;
        let transport = self.pinned_with_ticket(ticket)?;
        let reply = self.guard(&transport, open_page(&transport, id, &path).await)?;
        let url = page_absolute_url(&self.paired_origin()?, &reply.url)?;

        Ok(PageLink {
            link_id: reply.link_id,
            url,
            title: reply.title,
            size: reply.size,
            expires_in_secs: reply.expires_in_secs,
        })
    }

    pub async fn renew_page_link(
        self: &Arc<Self>,
        link_id: &str,
        ticket: Option<&str>,
    ) -> Result<u64, CoreError> {
        let transport = self.pinned_with_ticket(ticket)?;
        let reply = self.guard(&transport, renew_page(&transport, link_id).await)?;

        Ok(reply.expires_in_secs)
    }
}
