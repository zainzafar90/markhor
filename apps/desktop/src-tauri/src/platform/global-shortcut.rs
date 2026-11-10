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

/* off unless set */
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

/* a bare key would steal typing everywhere */
pub fn parse_combo(combo: &str) -> Result<Shortcut, String> {
    let shortcut: Shortcut = combo
        .trim()
        .parse()
        .map_err(|error| format!("{combo} is not a shortcut: {error}"))?;

    if shortcut.mods.is_empty() {
        return Err(format!("{combo} needs a modifier key such as Cmd or Alt"));
    }

    Ok(shortcut)
}

/* old off, new on; a refused new one keeps the old */
pub fn swap_shortcut(app: &AppHandle, old: Option<&str>, new: Option<&str>) -> Result<(), String> {
    let next = new.map(parse_combo).transpose()?;
    let global = app.global_shortcut();

    if let Some(old) = old.map(parse_combo).transpose()? {
        global
            .unregister(old)
            .map_err(|error| format!("cannot release the old shortcut: {error}"))?;
    }

    let Some(next) = next else {
        return Ok(());
    };

    global
        .on_shortcut(next, |app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                focus_composer(app);
            }
        })
        .map_err(|error| format!("{} is taken by another app ({error})", next.into_string()))
}

#[cfg(test)]
mod tests {
    use super::parse_combo;

    #[test]
    fn a_shortcut_needs_a_modifier() {
        assert!(parse_combo("Alt+Space").is_ok());
        assert!(parse_combo("Space").is_err());
        assert!(parse_combo("nonsense+").is_err());
    }
}
