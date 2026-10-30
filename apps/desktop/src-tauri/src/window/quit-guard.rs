use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

use crate::shell::state::Shell;

pub fn quit_message(running: usize) -> String {
    let runs = match running {
        1 => "1 run is".to_owned(),
        _ => format!("{running} runs are"),
    };

    format!("{runs} still going. They keep running on the server after Markhor quits.")
}

fn quit_now(app: &AppHandle) {
    app.state::<Shell>().lock().quitting = true;
    app.exit(0);
}

/* B8: never stops a server or run */
pub fn request_quit(app: &AppHandle) {
    /* unknown or zero: quitting harms nothing */
    let running = match app.state::<Shell>().running_runs() {
        Some(running) if running > 0 => running,
        _ => return quit_now(app),
    };

    let quit_app = app.clone();

    app.dialog()
        .message(quit_message(running))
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
    fn says_runs_keep_going() {
        assert_eq!(
            quit_message(1),
            "1 run is still going. They keep running on the server after Markhor quits."
        );
        assert!(quit_message(3).starts_with("3 runs are"));
    }
}
