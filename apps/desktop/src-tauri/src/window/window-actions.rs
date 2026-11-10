use markhor_contract::ids::ConversationId;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow};

use crate::server::origin::chat_url;
use crate::shell::state::Shell;
use crate::window::chat_delivery::{hold_chat, is_loading, server_window};
use crate::window::main::{focus, focus_or_open, local_page, open_window, report, windows};

const ZOOM_STEP: f64 = 0.1;

pub enum Zoom {
    In,
    Out,
    Reset,
}

pub fn open_chat(app: &AppHandle, id: ConversationId) {
    let id = id.to_string();
    let shell = app.state::<Shell>();

    match server_window(app) {
        Some(window) if is_loading(app, window.label()) => {
            hold_chat(&mut shell.lock(), id);
            focus(&window);
        }
        Some(window) => {
            focus(&window);
            let opened = window.eval(format!("window.__markhorShell?.openChat({id:?})"));

            report(&window, "open chat", opened);
        }
        None => {
            hold_chat(&mut shell.lock(), id.to_owned());

            if let Err(error) = focus_or_open(app) {
                log::warn!("cannot open chat {id}: {error}");
            }
        }
    }
}

pub fn focus_composer(app: &AppHandle) {
    match focus_or_open(app) {
        Ok(window) => {
            let focused = window.eval("window.__markhorShell?.focusComposer()");

            report(&window, "focus the composer", focused);
        }
        Err(error) => log::warn!("cannot show Markhor: {error}"),
    }
}

/* same server, same token; sync keeps both live */
pub fn new_window(app: &AppHandle) {
    let origin = app.state::<Shell>().server_origin();
    let url = match origin.map(|origin| chat_url(&origin, None)) {
        Some(Ok(url)) => WebviewUrl::External(url),
        Some(Err(error)) => {
            log::warn!("{error}");
            return;
        }
        None => local_page(),
    };

    match open_window(app, url) {
        Ok(window) => focus(&window),
        Err(error) => log::warn!("{error}"),
    }
}

pub fn zoom(app: &AppHandle, change: Zoom) {
    let level = {
        let shell = app.state::<Shell>();
        let mut inner = shell.lock();

        inner.zoom = match change {
            Zoom::In => (inner.zoom + ZOOM_STEP).min(3.0),
            Zoom::Out => (inner.zoom - ZOOM_STEP).max(0.5),
            Zoom::Reset => 1.0,
        };
        inner.zoom
    };

    for window in windows(app) {
        report(&window, "zoom", window.set_zoom(level));
    }
}

fn focused_window(app: &AppHandle) -> Option<WebviewWindow> {
    windows(app)
        .into_iter()
        .find(|window| window.is_focused().unwrap_or(false))
}

pub fn reload_focused(app: &AppHandle) {
    if let Some(window) = focused_window(app) {
        report(&window, "reload", window.reload());
    }
}

/* page-owned menu item; fixed names only */
pub fn page_command(app: &AppHandle, name: &str) {
    if let Some(window) = focused_window(app) {
        let sent = window.eval(format!("window.__markhorShell?.command({name:?})"));

        report(&window, "run a menu command", sent);
    }
}

#[derive(Clone, Copy)]
pub enum Press {
    Fresh,
    Repeat,
}

/* held key must not close more windows */
pub fn close_target<T>(press: Press, focused: Option<T>) -> Option<T> {
    match press {
        Press::Fresh => focused,
        Press::Repeat => None,
    }
}

#[cfg(target_os = "macos")]
fn current_press() -> Press {
    use objc2_app_kit::{NSApplication, NSEventType};
    use objc2_foundation::MainThreadMarker;

    let Some(mtm) = MainThreadMarker::new() else {
        return Press::Fresh;
    };
    let repeating = NSApplication::sharedApplication(mtm)
        .currentEvent()
        /* isARepeat throws on non-key events */
        .is_some_and(|event| event.r#type() == NSEventType::KeyDown && event.isARepeat());

    if repeating {
        Press::Repeat
    } else {
        Press::Fresh
    }
}

#[cfg(not(target_os = "macos"))]
fn current_press() -> Press {
    Press::Fresh
}

pub fn close_window(app: &AppHandle) {
    let focused = windows(app)
        .into_iter()
        .find(|window| window.is_focused().unwrap_or(false));

    if let Some(window) = close_target(current_press(), focused) {
        report(&window, "close", window.close());
    }
}

pub fn wake_pages(app: &AppHandle) {
    for window in windows(app) {
        report(
            &window,
            "wake",
            window.eval("window.__markhorShell?.wake()"),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_press_closes_the_focused_window() {
        assert_eq!(close_target(Press::Fresh, Some("main-1")), Some("main-1"));
    }

    #[test]
    fn a_held_key_closes_nothing_more() {
        assert_eq!(close_target(Press::Repeat, Some("main-2")), None);
    }
}
