use std::sync::Arc;

use tauri::{AppHandle, Manager};

use crate::platform::notify::notify_waiting;
use crate::shell::state::Shell;
use crate::tracker::counts::{Waiting, newly_waiting};
use crate::tracker::run::{Publish, TrackerUpdate};
use crate::tray::menu::refresh_tray;
use crate::tray::state::Link;
use crate::window::main::windows;

fn any_window_focused(app: &AppHandle) -> bool {
    windows(app)
        .iter()
        .any(|window| window.is_focused().unwrap_or(false))
}

/* B14: one notice per newly waiting chat */
fn apply(app: &AppHandle, update: TrackerUpdate) -> Vec<Waiting> {
    let shell = app.state::<Shell>();
    let mut inner = shell.lock();

    match update {
        TrackerUpdate::Live(counts) => {
            let fresh = match (&inner.tray.link, &inner.tray.counts) {
                (Link::Live, Some(before)) => newly_waiting(before, &counts)
                    .into_iter()
                    .cloned()
                    .collect(),
                _ => Vec::new(),
            };

            inner.tray.link = Link::Live;
            inner.tray.counts = Some(counts);
            fresh
        }
        TrackerUpdate::Offline => {
            inner.tray.link = Link::Offline;
            Vec::new()
        }
        TrackerUpdate::TokenNeeded => {
            inner.tray.link = Link::TokenNeeded;
            inner.tray.counts = None;
            inner.tray.update = None;
            Vec::new()
        }
        TrackerUpdate::Update(latest) => {
            inner.tray.update = latest;
            Vec::new()
        }
    }
}

/* tray and window calls on main thread */
pub fn tracker_publish(app: AppHandle) -> Publish {
    Arc::new(move |update| {
        let app = app.clone();
        let main = app.clone();
        let scheduled = main.run_on_main_thread(move || {
            let fresh = apply(&app, update);

            refresh_tray(&app);

            if !fresh.is_empty() && !any_window_focused(&app) {
                notify_waiting(&fresh);
            }
        });

        if let Err(error) = scheduled {
            log::warn!("cannot update the menu bar item: {error}");
        }
    })
}
