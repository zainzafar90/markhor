use tauri::menu::{CheckMenuItem, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Manager, Runtime};

use crate::server::list::{MenuEntry, known_now, menu_entries};
use crate::shell::settings;
use crate::shell::state::Shell;

pub const ADD_SERVER: &str = "add-server";
const SWITCH_PREFIX: &str = "switch-server:";

pub fn switch_id(origin: &str) -> String {
    format!("{SWITCH_PREFIX}{origin}")
}

/* only ids this menu made carry an origin */
pub fn origin_in(id: &str) -> Option<&str> {
    id.strip_prefix(SWITCH_PREFIX)
        .filter(|origin| !origin.is_empty())
}

fn entries<R: Runtime>(app: &AppHandle<R>) -> Vec<MenuEntry> {
    let Some(shell) = app.try_state::<Shell>() else {
        return Vec::new();
    };

    match settings::load(&shell.settings_path) {
        Ok(loaded) => {
            let current = shell.lock().server.clone();

            menu_entries(&known_now(&loaded), current.as_ref())
        }
        Err(error) => {
            log::warn!("server menu: {error}");
            Vec::new()
        }
    }
}

pub fn switch_submenu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Submenu<R>> {
    let submenu = Submenu::new(app, "Switch Server", true)?;

    for entry in entries(app) {
        let id = switch_id(&entry.origin);

        submenu.append(&CheckMenuItem::with_id(
            app,
            id,
            &entry.label,
            true,
            entry.checked,
            None::<&str>,
        )?)?;
    }

    submenu.append(&PredefinedMenuItem::separator(app)?)?;
    submenu.append(&MenuItem::with_id(
        app,
        ADD_SERVER,
        "Add Server…",
        true,
        None::<&str>,
    )?)?;
    Ok(submenu)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_id_gives_back_its_origin() {
        let id = switch_id("https://box.ts.net");

        assert_eq!(origin_in(&id), Some("https://box.ts.net"));
    }

    #[test]
    fn other_menu_ids_carry_no_origin() {
        assert_eq!(origin_in(ADD_SERVER), None);
        assert_eq!(origin_in("app-settings"), None);
        assert_eq!(origin_in("switch-server:"), None);
    }
}
