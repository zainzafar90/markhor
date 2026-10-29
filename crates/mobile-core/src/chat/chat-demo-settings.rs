use zenro_contract::agent_controls::{PermissionMode, PlanMode};
use zenro_contract::block::ConversationSummary;

use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_settings::{
    ChatSettingsView, ModelOption, ModelsView, PermissionKind, PermissionOption,
};
use crate::inbox::inbox_agent::agent_kind;

pub fn permission_kind(mode: PermissionMode) -> PermissionKind {
    match mode {
        PermissionMode::Ask => PermissionKind::Ask,
        PermissionMode::AutoAcceptEdits => PermissionKind::AutoAcceptEdits,
        PermissionMode::Auto => PermissionKind::Auto,
        PermissionMode::FullAccess => PermissionKind::FullAccess,
    }
}

pub fn permission_options() -> Vec<PermissionOption> {
    let option = |kind, label: &str, detail: &str| PermissionOption {
        kind,
        label: label.to_owned(),
        detail: detail.to_owned(),
    };

    vec![
        option(
            PermissionKind::Ask,
            "Ask first",
            "Asks before edits and commands",
        ),
        option(
            PermissionKind::AutoAcceptEdits,
            "Accept edits",
            "Edits freely, asks for commands",
        ),
        option(
            PermissionKind::Auto,
            "Auto",
            "The agent decides what needs a check",
        ),
        option(PermissionKind::FullAccess, "Full access", "Never asks"),
    ]
}

pub fn settings_of(summary: &ConversationSummary, can_change: bool) -> ChatSettingsView {
    ChatSettingsView {
        agent: agent_kind(summary.harness),
        model: summary.default_model.clone(),
        effort: summary.effort.clone(),
        permission: permission_kind(summary.permission_mode),
        permission_options: permission_options(),
        plan: summary.plan == PlanMode::On,
        revision: summary.settings_revision,
        can_change,
    }
}

fn model(id: &str, label: &str, is_default: bool, efforts: &[&str]) -> ModelOption {
    ModelOption {
        id: id.to_owned(),
        label: label.to_owned(),
        is_default,
        efforts: efforts.iter().map(|effort| (*effort).to_owned()).collect(),
    }
}

pub fn demo_models(agent: AgentKind) -> ModelsView {
    let efforts = ["low", "medium", "high"];
    let models = match agent {
        AgentKind::Claude => vec![
            model("default", "Default", true, &efforts),
            model("sonnet", "Sonnet", false, &efforts),
            model("opus", "Opus", false, &efforts),
            model("haiku", "Haiku", false, &[]),
        ],
        _ => vec![
            model("default", "Default", true, &efforts),
            model("fast", "Fast", false, &[]),
        ],
    };

    ModelsView {
        agent,
        models,
        problem: None,
    }
}
