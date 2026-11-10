use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use crate::shell::settings;
use crate::shell::state::Shell;
use crate::window::nav::main_windows;

pub const WINDOW: Duration = Duration::from_millis(1500);

/* the page's own animation removes the hint */
const HINT_SCRIPT: &str = "(() => { const el = document.createElement('div'); \
el.textContent = 'Press quit again to quit Markhor'; \
el.setAttribute('role', 'status'); \
el.style.cssText = 'position:fixed;left:50%;bottom:32px;transform:translateX(-50%);z-index:2147483647;\
padding:8px 14px;border-radius:999px;font:13px system-ui;pointer-events:none;\
background:var(--bg-raised,#222);color:var(--text,#fff);border:1px solid var(--border,#444)'; \
document.body.append(el); \
el.animate([{opacity:1},{opacity:1,offset:0.8},{opacity:0}],{duration:1500}).onfinish = () => el.remove(); })();";

pub fn is_second(last: Option<Instant>, now: Instant) -> bool {
    last.is_some_and(|earlier| now.saturating_duration_since(earlier) <= WINDOW)
}

/* unreadable file: quit at once */
fn enabled(shell: &Shell) -> bool {
    settings::load(&shell.settings_path)
        .map(|loaded| loaded.quit_twice)
        .unwrap_or_else(|error| {
            log::warn!("quit twice setting unread: {error}");
            false
        })
}

fn show_hint(app: &AppHandle) {
    for window in main_windows(app) {
        crate::window::main::report(&window, "show quit hint", window.eval(HINT_SCRIPT));
    }
}

/* false: first press, hint shown, no quit */
pub fn passes(app: &AppHandle) -> bool {
    let shell = app.state::<Shell>();

    if !enabled(&shell) {
        return true;
    }

    let now = Instant::now();
    let mut inner = shell.lock();

    if is_second(inner.last_quit_press, now) {
        inner.last_quit_press = None;
        return true;
    }

    inner.last_quit_press = Some(now);
    drop(inner);
    show_hint(app);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_press_inside_the_window_counts_as_second() {
        let start = Instant::now();

        assert!(!is_second(None, start));
        assert!(is_second(Some(start), start + Duration::from_millis(900)));
        assert!(!is_second(Some(start), start + Duration::from_millis(1600)));
    }
}
