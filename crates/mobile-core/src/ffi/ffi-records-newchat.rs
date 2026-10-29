use crate::ffi::ffi_records::AgentKind;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ProjectOption {
    pub id: String,
    pub name: String,
    pub path_label: String,
    pub default_agent: AgentKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct AgentOption {
    pub agent: AgentKind,
    pub is_default: bool,
}
