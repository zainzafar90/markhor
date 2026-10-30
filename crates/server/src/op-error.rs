use markhor_contract::reply::ErrorCode;

/* Rejected stores nothing; Persistence means outcome unknown */
#[derive(Debug, thiserror::Error)]
pub enum OpError {
    #[error("{message}")]
    Rejected {
        code: ErrorCode,
        message: String,
        detail: Option<String>,
    },
    #[error("persistence failed: {0}")]
    Persistence(String),
}

impl OpError {
    pub fn rejected(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Rejected {
            code,
            message: message.into(),
            detail: None,
        }
    }

    /* redacted output the client may show under the message */
    pub fn with_detail(self, detail: impl Into<String>) -> Self {
        match self {
            Self::Rejected { code, message, .. } => Self::Rejected {
                code,
                message,
                detail: Some(detail.into()),
            },
            other => other,
        }
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::rejected(ErrorCode::Invalid, message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::rejected(ErrorCode::NotFound, message)
    }

    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Rejected { code, .. } => *code,
            Self::Persistence(_) => ErrorCode::PersistenceFailed,
        }
    }
}

impl From<rusqlite::Error> for OpError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Persistence(error.to_string())
    }
}

impl From<serde_json::Error> for OpError {
    fn from(error: serde_json::Error) -> Self {
        Self::Persistence(format!("stored json is invalid: {error}"))
    }
}
