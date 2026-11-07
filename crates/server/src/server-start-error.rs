use std::net::SocketAddr;

use crate::op_error::OpError;

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("data dir: {0}")]
    DataDir(String),
    #[error("{0}")]
    Locked(String),
    #[error("token: {0}")]
    Token(String),
    #[error("push: {0}")]
    Push(String),
    #[error("update: {0}")]
    Update(String),
    #[error("store: {0}")]
    Store(#[from] OpError),
    #[error("bind {addr}: {error}")]
    Bind {
        addr: SocketAddr,
        error: std::io::Error,
    },
}
