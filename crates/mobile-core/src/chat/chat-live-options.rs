use std::sync::Arc;

use markhor_contract::agent_options::AgentOptionsChange;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live_reply::apply_reply;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_options::OptionsChange;
use crate::ffi::ffi_records_settings::ChatSettingsView;
use crate::wire::wire_api_options as api;

impl ChatCtx {
    pub async fn options_real(
        self: &Arc<Self>,
        change: OptionsChange,
    ) -> Result<ChatSettingsView, CoreError> {
        let transport = self.pinned()?;
        let chat = self.chat_id()?;
        let body = AgentOptionsChange {
            fast_mode: change.fast_mode,
            thinking: change.thinking,
            expected_settings_revision: Some(self.lock().settings.revision),
        };
        let reply = self.settle(
            &transport,
            api::change_agent_options(&transport, chat, &body).await,
        )?;
        let mut state = self.lock();
        let settings = &mut state.settings;

        settings.fast_mode = reply.agent_options.fast_mode;
        settings.thinking = reply.agent_options.thinking;
        apply_reply(settings, reply);

        let shown = settings.clone();

        drop(state);
        self.changed(&[ChatChange::Settings]);

        Ok(shown)
    }

    pub fn options_demo(self: &Arc<Self>, change: &OptionsChange) -> ChatSettingsView {
        let mut state = self.lock();
        let settings = &mut state.settings;

        settings.fast_mode = change.fast_mode.or(settings.fast_mode);
        settings.thinking = change.thinking.or(settings.thinking);
        settings.revision += 1;

        let shown = settings.clone();

        drop(state);
        self.changed(&[ChatChange::Settings]);

        shown
    }
}
