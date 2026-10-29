use serde::de::DeserializeOwned;
use zenro_contract::reply::{ErrorCode, ErrorReply};

use crate::ffi::ffi_error::CoreError;
use crate::wire::wire_request::Reply;

/* an unknown outcome is not a failure: the write may have landed */
#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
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
        matches!(self, Self::Rejected { status: 401, .. })
    }

    pub fn code(&self) -> Option<ErrorCode> {
        match self {
            Self::Rejected { error, .. } => Some(error.error),
            Self::Unknown { .. } => None,
        }
    }
}

/* 2xx must decode; anything else must be a contract error */
pub fn decode_reply<T: DeserializeOwned>(reply: &Reply) -> ApiResult<T> {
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
    /* never echo the body: it may hold a message */
    fn classify_name(&self) -> &'static str {
        match self.classify() {
            serde_json::error::Category::Io => "io",
            serde_json::error::Category::Syntax => "syntax",
            serde_json::error::Category::Data => "shape",
            serde_json::error::Category::Eof => "truncated",
        }
    }
}

/* a rejection or an unknown outcome as the error native sees */
pub fn into_core(failure: Failure) -> CoreError {
    match failure {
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
