use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use crate::update::service::{Updates, now_unix};

const FIRST_CHECK_DELAY: Duration = Duration::from_secs(10);
/* monotonic sleep pauses while a Mac sleeps */
const TICK: Duration = Duration::from_secs(15 * 60);
const DAY_SECS: u64 = 24 * 60 * 60;

/* a clock set back counts as due */
pub fn is_due(now_unix: u64, last_check_unix: Option<u64>) -> bool {
    match last_check_unix {
        None => true,
        Some(last) => now_unix < last || now_unix - last >= DAY_SECS,
    }
}

/* once a day by the wall clock */
pub async fn run_daily(updates: Arc<Updates>, mut shutdown: watch::Receiver<bool>) {
    if updates.current.is_none() {
        return;
    }

    let mut wait = FIRST_CHECK_DELAY;

    loop {
        tokio::select! {
            _ = shutdown.wait_for(|stop| *stop) => return,
            () = tokio::time::sleep(wait) => {}
        }

        if is_due(now_unix(), updates.last_check_unix()) {
            updates.check(false).await;
        }

        wait = TICK;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_794_000_000;

    #[test]
    fn the_first_check_is_due() {
        assert!(is_due(NOW, None));
    }

    #[test]
    fn a_day_of_wall_clock_is_due_however_long_the_mac_slept() {
        assert!(!is_due(NOW, Some(NOW - DAY_SECS + 1)));
        assert!(is_due(NOW, Some(NOW - DAY_SECS)));
        assert!(is_due(NOW, Some(NOW - 3 * DAY_SECS)));
    }

    #[test]
    fn a_clock_set_back_is_due() {
        assert!(is_due(NOW, Some(NOW + 60)));
    }
}
