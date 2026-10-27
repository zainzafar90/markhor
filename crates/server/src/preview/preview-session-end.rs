use std::future::Future;
use std::pin::Pin;
use std::task::Context;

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
        let _ = self.0.changed().await;
    }
}

/* for a body that must stop mid-stream when its session ends */
pub struct EndWatch {
    ended: Pin<Box<dyn Future<Output = ()> + Send>>,
    cut: bool,
}

impl EndWatch {
    pub fn new(session: SessionEnd) -> Self {
        Self {
            ended: Box::pin(session.ended()),
            cut: false,
        }
    }

    pub fn is_cut(&mut self, cx: &mut Context<'_>) -> bool {
        if !self.cut && self.ended.as_mut().poll(cx).is_ready() {
            self.cut = true;
        }

        self.cut
    }
}
