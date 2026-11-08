/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts */
use std::fmt;

use crate::session::thread_missing;

pub const INVALID_REQUEST: i64 = -32600;

#[derive(Debug, PartialEq, Clone)]
pub struct RpcError {
    pub code: Option<i64>,
    pub message: String,
}

impl RpcError {
    pub fn new(code: Option<i64>, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn thread_missing(&self) -> bool {
        self.code == Some(INVALID_REQUEST) && thread_missing(&self.message)
    }
}

impl fmt::Display for RpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
