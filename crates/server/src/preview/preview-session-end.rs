use tokio::sync::watch;

/* resolves once the session is gone: revoked, expired or its slot closed */
#[derive(Debug, Clone)]
pub struct SessionEnd(watch::Receiver<()>);

impl SessionEnd {
    pub fn new() -> (watch::Sender<()>, Self) {
        let (sender, receiver) = watch::channel(());

        (sender, Self(receiver))
    }

    /* nothing is ever sent; only dropping the sender wakes this */
    pub async fn ended(mut self) {
        while self.0.changed().await.is_ok() {}
    }
}
