use crate::op_error::OpError;

/* Refused: a rule said no, the agent may adjust. Failed: Markhor broke */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpFailure {
    Refused(String),
    Failed(String),
}

pub type McpResult<T> = Result<T, McpFailure>;

impl McpFailure {
    pub fn refused(reason: impl Into<String>) -> Self {
        Self::Refused(reason.into())
    }

    pub fn reason(&self) -> &str {
        match self {
            Self::Refused(reason) | Self::Failed(reason) => reason,
        }
    }
}

impl From<OpError> for McpFailure {
    fn from(error: OpError) -> Self {
        match error {
            OpError::Rejected { message, .. } => Self::Refused(message),
            OpError::Persistence(detail) => {
                tracing::error!(%detail, "mcp tool storage failed");

                Self::Failed("Markhor could not confirm that; retry with the same key".to_owned())
            }
        }
    }
}
