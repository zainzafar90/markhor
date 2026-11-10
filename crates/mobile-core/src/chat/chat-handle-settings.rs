use std::sync::Arc;

use crate::chat::chat_demo_settings::{demo_models, label_of};
use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_settings::{
    ChatSettingsView, ModelsView, PendingSwitchView, SettingsChange, SwitchedAgent,
};
use crate::newchat::newchat_options::harness_of;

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
        state.settings.model_label = label_of(&known, model);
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

fn demo_switch(ctx: &crate::chat::chat_ctx::ChatCtx, agent: AgentKind) -> SwitchedAgent {
    let known = demo_models(agent);
    let mut state = ctx.lock();

    state.settings.agent = agent;
    state.settings.acp_agent = None;
    state.settings.model = "default".to_owned();
    state.settings.model_label = label_of(&known, "default");

    let settings = state.settings.clone();

    drop(state);

    if let Ok(harness) = harness_of(agent)
        && let Some(chat) = ctx
            .session
            .lock()
            .chats
            .iter_mut()
            .find(|chat| chat.conversation_id.to_string() == ctx.id)
    {
        chat.harness = harness;
    }

    ctx.changed(&[
        ChatChange::Header,
        ChatChange::Settings,
        ChatChange::Composer,
    ]);

    SwitchedAgent {
        settings,
        mode_note: None,
    }
}

#[uniffi::export]
impl ChatHandle {
    pub fn settings(&self) -> ChatSettingsView {
        self.ctx.lock().settings.clone()
    }

    /* once: the chosen model was not kept */
    pub fn take_model_note(&self) -> Option<String> {
        self.ctx.session.take_model_note(&self.ctx.id)
    }

    pub async fn models(&self, agent: AgentKind) -> Result<ModelsView, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return Ok(demo_models(agent));
            }

            ctx.models_real(agent).await
        })
        .await
    }

    /* the new agent runs the next message */
    pub async fn switch_agent(
        &self,
        agent: AgentKind,
        acp_agent: Option<String>,
        model: Option<String>,
    ) -> Result<SwitchedAgent, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return Ok(demo_switch(&ctx, agent));
            }

            ctx.switch_real(agent, acp_agent, model).await
        })
        .await
    }

    /* none: no switch waits for a message */
    pub async fn pending_switch(&self) -> Result<Option<PendingSwitchView>, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return Ok(None);
            }

            ctx.pending_real().await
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

            ctx.apply_real(change).await
        })
        .await
    }
}
