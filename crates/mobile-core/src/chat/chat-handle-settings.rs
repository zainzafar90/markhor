use std::sync::Arc;

use crate::chat::chat_demo_settings::demo_models;
use crate::chat::chat_handle::{ChatHandle, unavailable};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_chat::ChatChange;
use crate::ffi::ffi_records_settings::{ChatSettingsView, ModelsView, SettingsChange};

fn apply(
    ctx: &crate::chat::chat_ctx::ChatCtx,
    change: &SettingsChange,
) -> Result<ChatSettingsView, CoreError> {
    let mut state = ctx.lock();
    let known = demo_models(state.settings.agent);

    if let Some(model) = &change.model {
        if !known.models.iter().any(|option| &option.id == model) {
            return Err(CoreError::invalid("unknown model"));
        }

        state.settings.model.clone_from(model);
    }

    if let Some(effort) = &change.effort {
        state.settings.effort.clone_from(effort);
    }

    if let Some(permission) = change.permission {
        state.settings.permission = permission;
    }

    if let Some(plan) = change.plan {
        state.settings.plan = plan;
    }

    state.settings.revision += 1;

    let view = state.settings.clone();

    drop(state);
    ctx.changed(&[ChatChange::Settings]);

    Ok(view)
}

#[uniffi::export]
impl ChatHandle {
    pub fn settings(&self) -> ChatSettingsView {
        self.ctx.lock().settings.clone()
    }

    pub async fn models(&self, agent: AgentKind) -> Result<ModelsView, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return Ok(demo_models(agent));
            }

            Err(unavailable())
        })
        .await
    }

    pub async fn apply_settings(
        &self,
        change: SettingsChange,
    ) -> Result<ChatSettingsView, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return apply(&ctx, &change);
            }

            Err(unavailable())
        })
        .await
    }
}
