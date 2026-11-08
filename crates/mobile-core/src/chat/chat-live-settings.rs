use std::sync::Arc;

use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::chat_settings::ChatSettings;
use markhor_contract::harness::Harness;
use markhor_contract::model_list::ModelsReply;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_settings::{
    ChatSettingsView, ModelOption, ModelsView, PermissionKind, SettingsChange,
};
use crate::wire::wire_api_chat as api;

fn harness(agent: AgentKind) -> Harness {
    match agent {
        AgentKind::Claude => Harness::Claude,
        AgentKind::Codex => Harness::Codex,
        AgentKind::Opencode => Harness::Opencode,
        AgentKind::Pi => Harness::Pi,
        AgentKind::Cursor => Harness::Cursor,
        AgentKind::Acp => Harness::Acp,
        AgentKind::Fake => Harness::Fake,
    }
}

fn mode(kind: PermissionKind) -> PermissionMode {
    match kind {
        PermissionKind::Ask => PermissionMode::Ask,
        PermissionKind::AutoAcceptEdits => PermissionMode::AutoAcceptEdits,
        PermissionKind::Auto => PermissionMode::Auto,
        PermissionKind::FullAccess => PermissionMode::FullAccess,
    }
}

fn is_alias(model: &markhor_contract::model_list::ModelInfo) -> bool {
    model.id == "default" || model.label.eq_ignore_ascii_case("default")
}

fn option(model: &markhor_contract::model_list::ModelInfo) -> ModelOption {
    ModelOption {
        id: model.id.clone(),
        label: model.label.clone(),
        is_default: model.is_default,
        efforts: model.efforts.clone().unwrap_or_default(),
        default_effort: model
            .efforts
            .as_ref()
            .and_then(|each| each.iter().find(|name| *name == "medium").cloned()),
    }
}

/* "Default (Sonnet 5.5)" names the real model */
fn default_label(alias: &markhor_contract::model_list::ModelInfo) -> &str {
    alias
        .label
        .strip_prefix("Default (")
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or("Agent default")
}

/* alias hidden; its real model is marked default */
pub(crate) fn view(agent: AgentKind, reply: &ModelsReply) -> ModelsView {
    let found = reply
        .agents
        .iter()
        .find(|each| each.harness == harness(agent));
    let listed = found
        .and_then(|each| each.models.as_ref())
        .cloned()
        .unwrap_or_default();
    let alias = listed
        .iter()
        .find(|model| is_alias(model) && model.is_default);
    let mut models: Vec<ModelOption> = listed
        .iter()
        .filter(|model| !is_alias(model))
        .map(option)
        .collect();

    let alias = alias.filter(|_| !models.iter().any(|model| model.is_default));
    let named = alias.and_then(|alias| {
        let label = default_label(alias);

        models
            .iter_mut()
            .find(|model| model.label == label)
            .map(|model| (alias, model))
    });

    if let Some((alias, model)) = named {
        model.is_default = true;

        if model.efforts.is_empty() {
            model.efforts = option(alias).efforts;
            model.default_effort = option(alias).default_effort;
        }
    } else if let Some(alias) = alias {
        models.insert(
            0,
            ModelOption {
                id: "default".to_owned(),
                label: default_label(alias).to_owned(),
                ..option(alias)
            },
        );
    }

    ModelsView {
        agent,
        models,
        problem: found.and_then(|each| each.problem.clone()),
    }
}

#[cfg(test)]
pub fn shown(agent: AgentKind, reply: &ModelsReply) -> ModelsView {
    view(agent, reply)
}

impl ChatCtx {
    pub async fn models_real(self: &Arc<Self>, agent: AgentKind) -> Result<ModelsView, CoreError> {
        let transport = self.pinned()?;
        let project = self.summary().and_then(|chat| chat.project_id);
        let project = project.filter(|_| agent == AgentKind::Opencode);
        let reply = self.settle(
            &transport,
            api::models(&transport, harness(agent), project).await,
        )?;
        let shown = view(agent, &reply);
        let mut state = self.lock();

        if state.settings.agent == agent {
            let id = state.settings.model.clone();

            state.settings.model_label = crate::chat::chat_demo_settings::label_of(&shown, &id);
        }

        drop(state);
        self.changed(&[ChatChange::Settings]);

        Ok(shown)
    }

    pub async fn apply_real(
        self: &Arc<Self>,
        change: SettingsChange,
    ) -> Result<ChatSettingsView, CoreError> {
        let transport = self.pinned()?;
        let chat = self.chat_id()?;

        if change == SettingsChange::default() {
            return Err(CoreError::invalid("nothing to change"));
        }

        let body = ChatSettings {
            subagents: None,
            default_model: change.model.clone(),
            permission_mode: change.permission.map(mode),
            plan: change
                .plan
                .map(|on| if on { PlanMode::On } else { PlanMode::Off }),
            effort: change.effort.clone(),
            expected_settings_revision: Some(self.lock().settings.revision),
        };
        let reply = self.settle(
            &transport,
            api::change_settings(&transport, chat, &body).await,
        )?;
        let mut state = self.lock();
        let settings = &mut state.settings;

        settings.revision = reply.settings_revision;
        settings.effort = reply.effort;
        settings.plan = reply.plan == PlanMode::On;
        settings.permission =
            crate::chat::chat_demo_settings::permission_kind(reply.permission_mode);

        if settings.model != reply.default_model {
            settings.model_label =
                crate::chat::chat_demo_settings::shown_id(settings.agent, &reply.default_model);
            settings.model = reply.default_model;
        }

        let shown = settings.clone();

        drop(state);
        self.changed(&[ChatChange::Settings]);

        Ok(shown)
    }
}

#[cfg(test)]
#[path = "chat-live-settings-tests.rs"]
mod tests;
