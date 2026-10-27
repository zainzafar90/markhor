use tauri::{AppHandle, Manager};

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
