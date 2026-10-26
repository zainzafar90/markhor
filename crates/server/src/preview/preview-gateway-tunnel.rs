use std::sync::Arc;

use hyper::upgrade::OnUpgrade;
use hyper_util::rt::TokioIo;
use tokio::io::copy_bidirectional;

use crate::preview::slot::{ActiveGuard, SlotShared};

/* WebSocket bytes pass untouched until either side or the slot ends */
pub async fn tunnel(
    shared: Arc<SlotShared>,
    browser: OnUpgrade,
    upstream: OnUpgrade,
    _active: ActiveGuard,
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
        copied = copy_bidirectional(&mut browser, &mut upstream) => {
            if let Err(error) = copied {
                tracing::debug!(slot = shared.index, %error, "preview tunnel ended");
            }
        }
    }
}
