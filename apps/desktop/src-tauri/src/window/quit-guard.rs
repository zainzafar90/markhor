use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

use crate::shell::settings;
use crate::shell::state::Shell;

fn chats(count: usize) -> String {
    match count {
        1 => "1 chat".to_owned(),
        _ => format!("{count} chats"),
    }
}

fn what_is_busy(running: usize, waiting: usize) -> String {
    match (running, waiting) {
        (running, 0) => format!("{} still running.", chats(running)),
        (0, waiting) => format!("{} waiting for you.", chats(waiting)),
        (running, waiting) => format!("{} running and {waiting} waiting for you.", chats(running)),
    }
}

fn what_stays(started_here: bool) -> &'static str {
    if started_here {
        "Markhor started the server on this Mac and leaves it running, so runs carry on."
    } else {
        "The server keeps running, so runs carry on."
    }
}

pub fn quit_message(running: usize, waiting: usize, started_here: bool) -> String {
    format!(
        "{} {} Quit anyway?",
        what_is_busy(running, waiting),
        what_stays(started_here)
    )
}

fn quit_now(app: &AppHandle) {
    app.state::<Shell>().lock().quitting = true;
    app.exit(0);
}

/* unreadable file: ask, the safe side */
fn confirm_enabled(shell: &Shell) -> bool {
    settings::load(&shell.settings_path)
        .map(|loaded| loaded.confirm_quit)
        .unwrap_or_else(|error| {
            log::warn!("quit confirmation setting unread: {error}");
            true
        })
}

/* never stops a server or run */
pub fn request_quit(app: &AppHandle) {
    if !crate::window::quit_twice::passes(app) {
        return;
    }

    let shell = app.state::<Shell>();
    /* unknown or none busy: quitting harms nothing */
    let (running, waiting, started_here) = match shell.busy_chats() {
        Some((running, waiting)) if running + waiting > 0 && confirm_enabled(&shell) => {
            (running, waiting, shell.lock().own_pid.is_some())
        }
        _ => return quit_now(app),
    };
    let quit_app = app.clone();

    app.dialog()
        .message(quit_message(running, waiting, started_here))
        .title("Quit Markhor?")
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Quit".to_owned(),
            "Cancel".to_owned(),
        ))
        .show(move |quit| {
            if quit {
                quit_now(&quit_app);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_what_is_busy() {
        assert_eq!(what_is_busy(1, 0), "1 chat still running.");
        assert_eq!(what_is_busy(0, 2), "2 chats waiting for you.");
        assert_eq!(what_is_busy(2, 1), "2 chats running and 1 waiting for you.");
    }

    #[test]
    fn says_the_server_keeps_running_either_way() {
        assert_eq!(
            quit_message(2, 0, false),
            "2 chats still running. The server keeps running, so runs carry on. Quit anyway?"
        );
        assert!(quit_message(1, 0, true).contains("started the server on this Mac"));
    }
}
