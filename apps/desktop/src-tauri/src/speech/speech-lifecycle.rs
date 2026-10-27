use tauri::{AppHandle, Manager, WebviewWindow, WindowEvent};

use crate::speech::bridge::{drop_take, on_main};
use crate::speech::session::Speech;

/* a take never outlives the page that started it */
pub fn end_for_window(app: &AppHandle, label: &str) {
    let Some(id) = app.state::<Speech>().end_for(label) else {
        return;
    };

    log::info!("dictation ended: window {label} closed, left its page or lost it");

    if let Err(failure) = on_main(app, move || drop_take(id)) {
        log::warn!("cannot release dictation: {}", failure.message);
    }
}

pub fn end_when_destroyed(app: &AppHandle, window: &WebviewWindow) {
    let app = app.clone();
    let label = window.label().to_owned();

    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            end_for_window(&app, &label);
        }
    });
}
