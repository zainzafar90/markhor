use crate::ffi::ffi_records::AgentKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum PermissionKind {
    Ask,
    AutoAcceptEdits,
    Auto,
    FullAccess,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PermissionOption {
    pub kind: PermissionKind,
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ModelOption {
    pub id: String,
    pub label: String,
    pub is_default: bool,
    /* empty: the agent does not say */
    pub efforts: Vec<String>,
    pub default_effort: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ModelsView {
    pub agent: AgentKind,
    pub models: Vec<ModelOption>,
    /* why the list is cached or unknown */
    pub problem: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ChatSettingsView {
    pub agent: AgentKind,
    /* the acp agent id when agent is acp */
    pub acp_agent: Option<String>,
    /* the id; "default" means the agent's own default */
    pub model: String,
    /* default resolved to the default model's label */
    pub model_label: String,
    pub effort: String,
    pub permission: PermissionKind,
    pub permission_options: Vec<PermissionOption>,
    pub plan: bool,
    /* none: the agent decides */
    pub fast_mode: Option<bool>,
    pub thinking: Option<bool>,
    pub revision: u64,
    pub can_change: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SwitchedAgent {
    pub settings: ChatSettingsView,
    /* what the server changed to stay safe */
    pub mode_note: Option<String>,
}

/* picking this agent again undoes the switch */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PendingSwitchView {
    pub agent: AgentKind,
    pub acp_agent: Option<String>,
    pub model: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct SettingsChange {
    pub model: Option<String>,
    pub effort: Option<String>,
    pub permission: Option<PermissionKind>,
    pub plan: Option<bool>,
}
