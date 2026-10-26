use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use tokio::sync::Notify;

/* tests move wall time without sleeping; production never advances */
#[derive(Default)]
pub struct ClockSkew {
    seconds: AtomicI64,
    moved: Notify,
}

impl ClockSkew {
    pub fn now_unix(&self) -> Result<i64, String> {
        let real = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "system clock is before 1970".to_owned())?;
        let real =
            i64::try_from(real.as_secs()).map_err(|_| "system clock is out of range".to_owned())?;

        Ok(real + self.seconds.load(Ordering::SeqCst))
    }

    pub fn advance(&self, seconds: i64) {
        self.seconds.fetch_add(seconds, Ordering::SeqCst);
        self.moved.notify_one();
    }

    pub async fn moved(&self) {
        self.moved.notified().await;
    }
}
