use std::sync::Arc;

use markhor_contract::context_window::is_compact_command;
use markhor_contract::conversation_marks::MarkChange;
use markhor_contract::idle_compaction::IdleCompactionSetting;
use markhor_contract::shelf_setting::ShelfSetting;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_shared_settings::{IdleMode, ShelfServerSetting, after_of};
use crate::ffi::ffi_records_shelf::ShelfRule;
use crate::inbox::inbox_shelf_migrate::{kept_to_mark, known_chats};
use crate::session::session_core::Session;
use crate::wire::wire_api_settings as settings;

/* what a demo server holds, so the screens read back what they set */
#[derive(Default)]
pub struct DemoShared {
    pub shelf: Option<ShelfRule>,
    pub idle: Option<IdleMode>,
}

impl Session {
    pub async fn shelf_setting(
        self: &Arc<Self>,
        ticket: Option<&str>,
    ) -> Result<ShelfServerSetting, CoreError> {
        if self.demo {
            return Ok(self.demo_shelf());
        }

        let transport = self.pinned_with_ticket(ticket)?;
        let reply = self.guard(&transport, settings::shelf(&transport).await)?;

        Ok(reply.into())
    }

    pub async fn set_shelf_setting(
        self: &Arc<Self>,
        rule: ShelfRule,
        ticket: Option<&str>,
    ) -> Result<ShelfServerSetting, CoreError> {
        let after = after_of(rule.after_days)
            .ok_or_else(|| CoreError::invalid("shelve after must be 1, 3, 7, 14 days or never"))?;

        if self.demo {
            self.lock().demo_shared.shelf = Some(rule);

            return Ok(self.demo_shelf());
        }

        let transport = self.pinned_with_ticket(ticket)?;
        let body = ShelfSetting {
            after,
            keep_open_prs: rule.keep_open_prs,
        };
        let reply = self.guard(&transport, settings::set_shelf(&transport, &body).await)?;

        Ok(reply.into())
    }

    pub async fn idle_mode(self: &Arc<Self>, ticket: Option<&str>) -> Result<IdleMode, CoreError> {
        if self.demo {
            return Ok(self.lock().demo_shared.idle.unwrap_or(IdleMode::OnReturn));
        }

        let transport = self.pinned_with_ticket(ticket)?;
        let reply = self.guard(&transport, settings::idle_compaction(&transport).await)?;

        Ok(reply.mode.into())
    }

    pub async fn set_idle_mode(
        self: &Arc<Self>,
        mode: IdleMode,
        ticket: Option<&str>,
    ) -> Result<IdleMode, CoreError> {
        if self.demo {
            self.lock().demo_shared.idle = Some(mode);

            return Ok(mode);
        }

        let transport = self.pinned_with_ticket(ticket)?;
        let body = IdleCompactionSetting { mode: mode.into() };
        let reply = self.guard(
            &transport,
            settings::set_idle_compaction(&transport, &body).await,
        )?;

        Ok(reply.mode.into())
    }

    pub async fn set_keep_on_deck(
        self: &Arc<Self>,
        chat: &str,
        keep: bool,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        let change = MarkChange::KeepOnDeck { keep_on_deck: keep };

        self.mark(chat, change, ticket).await
    }

    /* ids this server knows are handled, marked or already marked */
    pub async fn migrate_kept(
        self: &Arc<Self>,
        local: Vec<String>,
        ticket: Option<&str>,
    ) -> Result<Vec<String>, CoreError> {
        let (to_mark, known) = {
            let state = self.lock();
            let known = known_chats(&local, &state.chats)
                .into_iter()
                .map(|chat| chat.conversation_id.to_string())
                .collect::<Vec<_>>();

            (kept_to_mark(&local, &state.chats), known)
        };

        for id in &to_mark {
            self.set_keep_on_deck(id, true, ticket).await?;
        }

        Ok(known)
    }

    /* the next send of this chat goes out without idle compaction */
    pub fn skip_idle_compaction_once(&self, chat: &str) {
        self.lock().skip_idle.insert(chat.to_owned());
    }

    /* once per request; a /compact send leaves it for the next */
    pub fn take_skip_idle(&self, chat: &str, text: &str) -> bool {
        !is_compact_command(text) && self.lock().skip_idle.remove(chat)
    }

    fn demo_shelf(&self) -> ShelfServerSetting {
        let saved = self.lock().demo_shared.shelf.clone();

        ShelfServerSetting {
            configured: saved.is_some(),
            rule: saved.unwrap_or_default(),
        }
    }
}

#[cfg(test)]
#[path = "session-shared-settings-tests.rs"]
mod tests;
