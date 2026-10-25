use tokio::sync::oneshot;

/* Unavailable: nothing to ask right now */
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProbeError {
    #[error("this agent has no such probe")]
    Unsupported,
    #[error("{0}")]
    Unavailable(String),
    #[error("{0}")]
    Failed(String),
}

pub type ProbeReply<T> = oneshot::Receiver<Result<T, ProbeError>>;

pub fn probe_answer<T>(answer: Result<T, ProbeError>) -> ProbeReply<T> {
    let (sender, receiver) = oneshot::channel();
    let _ = sender.send(answer);

    receiver
}
