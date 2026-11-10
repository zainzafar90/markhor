use std::sync::Arc;

use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_options_rules::toggles;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_options::{OptionToggle, OptionsChange};
use crate::ffi::ffi_records_settings::ChatSettingsView;

#[uniffi::export]
impl ChatHandle {
    /* saved state, for the picked model */
    pub fn option_toggles(&self, agent: AgentKind, model: String) -> Vec<OptionToggle> {
        let state = self.ctx.lock();

        toggles(
            agent,
            &model,
            state.settings.fast_mode,
            state.settings.thinking,
        )
    }

    pub async fn apply_agent_options(
        &self,
        change: OptionsChange,
    ) -> Result<ChatSettingsView, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        if change == OptionsChange::default() {
            return Err(CoreError::invalid("nothing to change"));
        }

        self.run(async move {
            if ctx.session.demo {
                return Ok(ctx.options_demo(&change));
            }

            ctx.options_real(change).await
        })
        .await
    }
}
