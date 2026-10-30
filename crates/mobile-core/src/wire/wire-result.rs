use markhor_contract::reply::{ErrorCode, ErrorReply};
use serde::de::DeserializeOwned;

use crate::ffi::ffi_error::CoreError;
use crate::wire::wire_request::Reply;

#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    Unauthorized,
    Rejected {
        status: u16,
        error: ErrorReply,
        retry_after_ms: Option<u64>,
    },
    Unknown {
        reason: String,
    },
}

pub type ApiResult<T> = Result<T, Failure>;

impl Failure {
    pub fn unknown(reason: impl Into<String>) -> Self {
        Self::Unknown {
            reason: reason.into(),
        }
    }

    pub fn is_unauthorized(&self) -> bool {
        matches!(self, Self::Unauthorized)
    }

    pub fn code(&self) -> Option<ErrorCode> {
        match self {
            Self::Rejected { error, .. } => Some(error.error),
            Self::Unauthorized | Self::Unknown { .. } => None,
        }
    }

    pub fn class(&self) -> String {
        match self {
            Self::Unauthorized => "unauthorized".to_owned(),
            Self::Rejected { status, error, .. } => format!("rejected {status} {:?}", error.error),
            Self::Unknown { .. } => "unknown".to_owned(),
        }
    }
}

pub fn decode_reply<T: DeserializeOwned>(reply: &Reply) -> ApiResult<T> {
    if reply.status == 401 {
        return Err(Failure::Unauthorized);
    }

    if (200..300).contains(&reply.status) {
        return serde_json::from_str(&reply.body).map_err(|error| {
            Failure::unknown(format!(
                "HTTP {} with invalid body ({})",
                reply.status,
                error.classify_name()
            ))
        });
    }

    match serde_json::from_str::<ErrorReply>(&reply.body) {
        Ok(error) => Err(Failure::Rejected {
            status: reply.status,
            error,
            retry_after_ms: reply.retry_after_ms,
        }),
        Err(_) => Err(Failure::unknown(format!(
            "HTTP {} without a contract error body",
            reply.status
        ))),
    }
}

trait ClassifyName {
    fn classify_name(&self) -> &'static str;
}

impl ClassifyName for serde_json::Error {
    fn classify_name(&self) -> &'static str {
        match self.classify() {
            serde_json::error::Category::Io => "io",
            serde_json::error::Category::Syntax => "syntax",
            serde_json::error::Category::Data => "shape",
            serde_json::error::Category::Eof => "truncated",
        }
    }
}

pub fn into_core(failure: Failure) -> CoreError {
    match failure {
        Failure::Unauthorized => CoreError::Unpaired,
        Failure::Unknown { reason } => CoreError::Offline { reason },
        Failure::Rejected {
            status,
            error,
            retry_after_ms,
        } => CoreError::Rejected {
            status,
            code: serde_json::to_value(error.error)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_default(),
            message: crate::wire::wire_redact::without_secrets(&error.message),
            retry_after_ms,
        },
    }
}

#[cfg(test)]
#[path = "wire-result-tests.rs"]
mod tests;
