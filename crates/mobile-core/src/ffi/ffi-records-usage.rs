use crate::ffi::ffi_records::AgentKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum LimitLevel {
    Ok,
    Warning,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct UsageLimit {
    pub key: String,
    pub agent: AgentKind,
    pub label: String,
    pub percent: u32,
    pub level: LimitLevel,
    pub reset_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct UsageIsland {
    pub primary: UsageLimit,
    pub others: Vec<UsageLimit>,
    pub observed_at_ms: i64,
}
