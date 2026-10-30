use markhor_contract::ids::ConversationId;
use markhor_contract::usage_limits::rfc3339_from_unix;
use uuid::Uuid;

use crate::ffi::ffi_error::CoreError;

pub fn id(kind: char, n: u16) -> Result<Uuid, CoreError> {
    Uuid::parse_str(&format!("01920000-0000-7000-8000-00000000{kind}{n:03}"))
        .map_err(|_| CoreError::internal("demo id"))
}

pub fn conversation(n: u16) -> Result<ConversationId, CoreError> {
    id('c', n).map(ConversationId)
}

pub fn at(now_ms: i64, minutes_ago: i64) -> Result<String, CoreError> {
    rfc3339_from_unix(now_ms / 1_000 - minutes_ago * 60)
        .ok_or_else(|| CoreError::internal("demo time"))
}
