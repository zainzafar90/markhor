#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum CoreError {
    #[error("invalid input: {reason}")]
    Invalid { reason: String },
    #[error("this phone is not paired")]
    Unpaired,
    #[error("no answer from the server: {reason}")]
    Offline { reason: String },
    #[error("server refused ({status} {code}): {message}")]
    Rejected {
        status: u16,
        code: String,
        message: String,
        retry_after_ms: Option<u64>,
    },
    #[error("secure storage failed: {reason}")]
    Storage { transient: bool, reason: String },
    #[error("nothing is waiting on this any more")]
    NotPending,
    #[error("cancelled")]
    Cancelled,
    #[error("the run changed since you looked")]
    RunChanged,
    #[error("internal error: {reason}")]
    Internal { reason: String },
}

impl CoreError {
    pub fn invalid(reason: &str) -> Self {
        Self::Invalid {
            reason: reason.to_owned(),
        }
    }

    pub fn internal(reason: impl Into<String>) -> Self {
        Self::Internal {
            reason: reason.into(),
        }
    }
}

impl CoreError {
    pub fn class(&self) -> &'static str {
        match self {
            Self::Invalid { .. } => "invalid",
            Self::Unpaired => "unpaired",
            Self::Offline { .. } => "offline",
            Self::Rejected { .. } => "rejected",
            Self::Storage { .. } => "storage",
            Self::NotPending => "not pending",
            Self::Cancelled => "cancelled",
            Self::RunChanged => "run changed",
            Self::Internal { .. } => "internal",
        }
    }
}
