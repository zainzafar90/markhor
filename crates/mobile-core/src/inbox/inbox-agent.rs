use markhor_contract::harness::Harness;

use crate::ffi::ffi_records::AgentKind;

pub fn agent_kind(harness: Harness) -> AgentKind {
    match harness {
        Harness::Claude => AgentKind::Claude,
        Harness::Codex => AgentKind::Codex,
        Harness::Opencode => AgentKind::Opencode,
        Harness::Pi => AgentKind::Pi,
        Harness::Cursor => AgentKind::Cursor,
        Harness::Acp => AgentKind::Acp,
        Harness::Fake => AgentKind::Fake,
    }
}
