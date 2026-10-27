use std::sync::Arc;

use hyper::upgrade::OnUpgrade;
use hyper_util::rt::TokioIo;
use tokio::io::copy_bidirectional;
use tokio::sync::OwnedSemaphorePermit;

use crate::preview::session_end::SessionEnd;
use crate::preview::slot::{ActiveGuard, SlotShared};

/* the connection's slot in the limit stays taken while an upgrade is open */
#[derive(Clone)]
pub struct ConnectionHold {
    _permit: Arc<OwnedSemaphorePermit>,
}

impl ConnectionHold {
    pub fn new(permit: OwnedSemaphorePermit) -> Self {
        Self {
            _permit: Arc::new(permit),
        }
    }
}

pub async fn tunnel(
    shared: Arc<SlotShared>,
    browser: OnUpgrade,
    upstream: OnUpgrade,
    _active: ActiveGuard,
    _hold: Option<ConnectionHold>,
    session: SessionEnd,
) {
    let (browser, upstream) = match tokio::try_join!(browser, upstream) {
        Ok(pair) => pair,
        Err(error) => {
            tracing::debug!(slot = shared.index, %error, "preview upgrade did not complete");

            return;
        }
    };
    let mut browser = TokioIo::new(browser);
    let mut upstream = TokioIo::new(upstream);
    let mut closed = shared.close_signal();

    tokio::select! {
        _ = closed.wait_for(|stop| *stop) => {}
        () = session.ended() => {
            tracing::debug!(slot = shared.index, "preview tunnel cut: its session ended");
        }
        copied = copy_bidirectional(&mut browser, &mut upstream) => {
            if let Err(error) = copied {
                tracing::debug!(slot = shared.index, %error, "preview tunnel ended");
            }
        }
    }
}
