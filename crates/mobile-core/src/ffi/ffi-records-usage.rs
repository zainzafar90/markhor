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
    /* "Claude 5-hour" */
    pub label: String,
    pub percent: u32,
    pub level: LimitLevel,
    /* "2h 12m", "reset" or "—" */
    pub reset_text: String,
}

/* null when no agent has a reading */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct UsageIsland {
    /* the most used window; the pill */
    pub primary: UsageLimit,
    pub others: Vec<UsageLimit>,
    /* newest reading */
    pub observed_at_ms: i64,
}
