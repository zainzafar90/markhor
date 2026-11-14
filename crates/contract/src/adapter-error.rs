#[derive(Debug, thiserror::Error)]
pub enum AdapterError {
    #[error("agent binary not found: {0}")]
    BinaryNotFound(String),
    #[error("failed to spawn agent: {0}")]
    Spawn(String),
    #[error("invalid turn request: {0}")]
    InvalidRequest(String),
    /* a plain sentence: the CLI is too old */
    #[error("{0}")]
    Unsupported(String),
    /* a plain sentence; the input stays untouched */
    #[error("{0}")]
    Overloaded(#[from] crate::agent_input_limits::InputOverload),
}
