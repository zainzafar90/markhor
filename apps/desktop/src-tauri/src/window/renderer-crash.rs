use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{Webview, Wry};

const WINDOW: Duration = Duration::from_secs(60);
const MAX_RELOADS: usize = 3;

static RECENT: Mutex<Vec<Instant>> = Mutex::new(Vec::new());

pub fn may_reload(recent: &mut Vec<Instant>, now: Instant) -> bool {
    recent.retain(|at| now.duration_since(*at) < WINDOW);

    if recent.len() >= MAX_RELOADS {
        return false;
    }

    recent.push(now);
    true
}

/* a dead WebContent leaves a blank window */
pub fn on_renderer_crash(webview: &Webview<Wry>) {
    let allowed = {
        let mut recent = RECENT
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        may_reload(&mut recent, Instant::now())
    };

    if !allowed {
        log::error!("web page crashed {MAX_RELOADS} times in a minute; not reloading");
        return;
    }

    log::warn!("web page process ended; reloading");

    if let Err(error) = webview.reload() {
        log::error!("cannot reload after a page crash: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_most_three_reloads_a_minute() {
        let start = Instant::now();
        let mut recent = Vec::new();
        let tries: Vec<bool> = (0..4).map(|_| may_reload(&mut recent, start)).collect();

        assert_eq!(tries, [true, true, true, false]);
        assert!(may_reload(&mut recent, start + WINDOW));
    }
}
