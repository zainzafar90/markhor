use std::sync::atomic::{AtomicU64, Ordering};
use tauri::menu::{AboutMetadata, CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Manager, Runtime};

use crate::server::list::{MenuEntry, menu_entries};
use crate::shell::state::Shell;
use crate::tray::menu::{NEW_WINDOW, QUIT};
use crate::updates::menu::CHECK_UPDATES;
use crate::window::prefs::spellcheck_on;
use crate::window::server_menu::{known_list, switch_submenu};

pub(super) const CLOSE_WINDOW: &str = "close-window";
pub(super) const SETTINGS: &str = "app-settings";
pub(super) const RELOAD: &str = "reload-page";
pub(super) const ZOOM_IN: &str = "zoom-in";
pub(super) const ZOOM_OUT: &str = "zoom-out";
pub(super) const ZOOM_RESET: &str = "zoom-reset";
pub(super) const GO_BACK: &str = "go-back";
pub(super) const GO_FORWARD: &str = "go-forward";
pub(super) const GO_NEW_CHAT: &str = "go-new-chat";
pub(super) const SPELLCHECK: &str = "toggle-spellcheck";
pub(super) const TOGGLE_SIDEBAR: &str = "toggle-sidebar";

fn item<R: Runtime>(
    app: &AppHandle<R>,
    id: &str,
    text: &str,
    keys: &str,
) -> tauri::Result<MenuItem<R>> {
    MenuItem::with_id(app, id, text, true, Some(keys))
}

static REFRESHES: AtomicU64 = AtomicU64::new(0);

/* web app owns these keys; items carry none */
pub fn build_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    build_menu_with(app, &[])
}

fn build_menu_with<R: Runtime>(
    app: &AppHandle<R>,
    servers: &[MenuEntry],
) -> tauri::Result<Menu<R>> {
    let separator = || PredefinedMenuItem::separator(app);

    let about = AboutMetadata {
        name: Some("Markhor".to_owned()),
        ..AboutMetadata::default()
    };

    let app_menu = Submenu::with_items(
        app,
        "Markhor",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("About Markhor"), Some(about))?,
            &MenuItem::with_id(app, CHECK_UPDATES, "Check for Updates…", true, None::<&str>)?,
            &separator()?,
            &MenuItem::with_id(app, SETTINGS, "Desktop Settings File…", true, None::<&str>)?,
            &switch_submenu(app, servers)?,
            &separator()?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &separator()?,
            &item(app, QUIT, "Quit Markhor", "CmdOrCtrl+Q")?,
        ],
    )?;

    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &separator()?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
            &separator()?,
            &CheckMenuItem::with_id(
                app,
                SPELLCHECK,
                "Check Spelling While Typing",
                true,
                spellcheck_on(app),
                None::<&str>,
            )?,
        ],
    )?;

    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[
            &MenuItem::with_id(app, TOGGLE_SIDEBAR, "Toggle Sidebar", true, None::<&str>)?,
            &item(app, RELOAD, "Reload", "CmdOrCtrl+R")?,
            &separator()?,
            &item(app, ZOOM_RESET, "Actual Size", "CmdOrCtrl+0")?,
            &item(app, ZOOM_IN, "Zoom In", "CmdOrCtrl+=")?,
            &item(app, ZOOM_OUT, "Zoom Out", "CmdOrCtrl+-")?,
            &separator()?,
            &PredefinedMenuItem::fullscreen(app, None)?,
        ],
    )?;

    let go = Submenu::with_items(
        app,
        "Go",
        true,
        &[
            &MenuItem::with_id(app, GO_BACK, "Back", true, None::<&str>)?,
            &MenuItem::with_id(app, GO_FORWARD, "Forward", true, None::<&str>)?,
            &separator()?,
            &MenuItem::with_id(app, GO_NEW_CHAT, "New Chat", true, None::<&str>)?,
        ],
    )?;

    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &item(app, NEW_WINDOW, "New Window", "CmdOrCtrl+Shift+N")?,
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, Some("Zoom"))?,
            &separator()?,
            &item(app, CLOSE_WINDOW, "Close Window", "CmdOrCtrl+W")?,
        ],
    )?;

    Menu::with_items(app, &[&app_menu, &edit, &view, &go, &window])
}

fn apply_menu(app: &AppHandle, entries: &[MenuEntry]) {
    let result = build_menu_with(app, entries).and_then(|menu| app.set_menu(menu));

    if let Err(error) = result {
        log::warn!("cannot update the app menu: {error}");
    }
}

/* newest refresh wins; read off-thread */
pub fn refresh_app_menu(app: &AppHandle) {
    let app = app.clone();
    let ticket = REFRESHES.fetch_add(1, Ordering::SeqCst) + 1;

    tauri::async_runtime::spawn_blocking(move || {
        let known = known_list(&app);
        let main = app.clone();

        let queued = app.run_on_main_thread(move || {
            if REFRESHES.load(Ordering::SeqCst) != ticket {
                return;
            }

            let current = main.state::<Shell>().lock().server.clone();

            apply_menu(&main, &menu_entries(&known, current.as_ref()));
        });

        if let Err(error) = queued {
            log::warn!("cannot update the app menu: {error}");
        }
    });
}
