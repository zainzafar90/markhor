use tauri::{AppHandle, Manager};

use crate::shell::state::Shell;
use crate::window::chat_delivery::{hold_prompt, is_loading, send_prompt, server_window};
use crate::window::main::{focus, focus_or_open};

/* prefilled, never sent; held while the page loads */
pub fn open_new_chat(app: &AppHandle, prompt: String) {
    let shell = app.state::<Shell>();

    match server_window(app) {
        Some(window) if !is_loading(app, window.label()) => {
            focus(&window);
            send_prompt(&window, &prompt);
        }
        held => {
            hold_prompt(&mut shell.lock(), prompt);

            match held {
                Some(window) => focus(&window),
                None => {
                    if let Err(error) = focus_or_open(app) {
                        log::warn!("cannot open a new chat: {error}");
                    }
                }
            }
        }
    }
}
