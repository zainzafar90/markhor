use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::window::actions::focus_composer;

fn tell(app: &AppHandle, message: String) {
    log::warn!("{message}");
    app.dialog()
        .message(message)
        .title("Markhor shortcut")
        .kind(MessageDialogKind::Warning)
        .show(|_| {});
}

/* B9: off unless set */
pub fn register_shortcut(app: &AppHandle, combo: Option<&str>) {
    let Some(combo) = combo else {
        return;
    };
    let shortcut: Shortcut = match combo.parse() {
        Ok(shortcut) => shortcut,
        Err(error) => return tell(app, format!("The shortcut {combo} is not valid: {error}")),
    };
    let registered = app
        .global_shortcut()
        .on_shortcut(shortcut, |app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                focus_composer(app);
            }
        });

    if let Err(error) = registered {
        tell(
            app,
            format!(
                "The shortcut {combo} is taken by another app ({error}). Pick another in Settings."
            ),
        );
    }
}
