use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::block::ConversationSummary;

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

pub fn settings_of(
    summary: &ConversationSummary,
    can_change: bool,
    models: Option<&ModelsView>,
) -> ChatSettingsView {
    ChatSettingsView {
        agent: agent_kind(summary.harness),
        acp_agent: summary.acp_agent.as_ref().map(ToString::to_string),
        model: summary.default_model.clone(),
        model_label: models.map_or_else(
            || shown_id(agent_kind(summary.harness), &summary.default_model),
            |known| label_of(known, &summary.default_model),
        ),
        effort: summary.effort.clone(),
        permission: permission_kind(summary.permission_mode),
        permission_options: permission_options(),
        plan: summary.plan == PlanMode::On,
        fast_mode: summary.agent_options.fast_mode,
        thinking: summary.agent_options.thinking,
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
        default_effort: efforts.contains(&"medium").then(|| "medium".to_owned()),
    }
}

const EFFORTS: [&str; 3] = ["low", "medium", "high"];

const OPENCODE: [&str; 12] = [
    "anthropic/claude-opus-5-5",
    "anthropic/claude-sonnet-5-5",
    "openai/gpt-6-astra",
    "openai/gpt-6-1-sol",
    "google/gemini-3-pro",
    "google/gemini-3-flash",
    "mistral/large-3",
    "mistral/codestral-3",
    "deepseek/v4",
    "qwen/qwen4-coder",
    "xai/grok-5",
    "meta/llama-5-405b",
];

pub fn demo_models(agent: AgentKind) -> ModelsView {
    let models = match agent {
        AgentKind::Claude => vec![
            model("claude-opus-5-5", "Claude Opus 5.5", true, &EFFORTS),
            model("claude-sonnet-5-5", "Claude Sonnet 5.5", false, &EFFORTS),
            model("claude-haiku-5-5", "Claude Haiku 5.5", false, &[]),
        ],
        AgentKind::Codex => vec![
            model("gpt-6-astra", "GPT-6-Astra", true, &EFFORTS),
            model("gpt-6-1-sol", "GPT-6.1-Sol", false, &EFFORTS),
            model("gpt-6-1-terra", "GPT-6.1 Terra", false, &EFFORTS),
        ],
        AgentKind::Opencode => OPENCODE
            .iter()
            .enumerate()
            .map(|(n, id)| model(id, id, n == 0, &[]))
            .collect(),
        _ => vec![model("default", "Default", true, &[])],
    };

    ModelsView {
        agent,
        models,
        problem: None,
    }
}

fn agent_name(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "Claude",
        AgentKind::Codex => "Codex",
        AgentKind::Opencode => "OpenCode",
        AgentKind::Pi => "Pi",
        AgentKind::Cursor => "Cursor",
        AgentKind::Acp => "ACP agent",
        AgentKind::Fake => "Fake agent",
    }
}

/* the word "default" is never shown bare */
pub fn shown_id(agent: AgentKind, id: &str) -> String {
    if id == "default" {
        format!("{} default", agent_name(agent))
    } else {
        id.to_owned()
    }
}

/* default resolves to the default model's label */
pub fn label_of(models: &ModelsView, id: &str) -> String {
    let found = models.models.iter().find(|option| {
        if id == "default" {
            option.is_default
        } else {
            option.id == id
        }
    });

    match found {
        Some(option) if option.label != "Agent default" => option.label.clone(),
        _ => shown_id(models.agent, id),
    }
}

/* a live chat before its list entry arrives */
pub fn unknown_settings() -> ChatSettingsView {
    ChatSettingsView {
        agent: AgentKind::Claude,
        acp_agent: None,
        model: "default".to_owned(),
        model_label: "Agent default".to_owned(),
        effort: "default".to_owned(),
        permission: PermissionKind::Ask,
        permission_options: permission_options(),
        plan: false,
        fast_mode: None,
        thinking: None,
        revision: 0,
        can_change: false,
    }
}
