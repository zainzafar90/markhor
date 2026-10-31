use std::sync::atomic::{AtomicU64, Ordering};
use tauri::menu::{AboutMetadata, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

use markhor_contract::ids::ConversationId;
use tauri::{AppHandle, Manager, Runtime};

use crate::server::list::{MenuEntry, menu_entries};
use crate::shell::state::Shell;
use crate::tray::menu::{NEW_WINDOW, OPEN, QUIT, STATUS};
use crate::window::actions::{Zoom, new_window, open_chat, page_command, zoom};
use crate::window::main::focus_or_open;
use crate::window::quit::request_quit;
use crate::window::server_menu::{known_list, switch_submenu};

const SETTINGS: &str = "app-settings";
const ZOOM_IN: &str = "zoom-in";
const ZOOM_OUT: &str = "zoom-out";
const ZOOM_RESET: &str = "zoom-reset";
const GO_BACK: &str = "go-back";
const GO_FORWARD: &str = "go-forward";
const GO_NEW_CHAT: &str = "go-new-chat";
const TOGGLE_SIDEBAR: &str = "toggle-sidebar";

fn item<R: Runtime>(
    app: &AppHandle<R>,
    id: &str,
    text: &str,
    keys: &str,
) -> tauri::Result<MenuItem<R>> {
    MenuItem::with_id(app, id, text, true, Some(keys))
}

static REFRESHES: AtomicU64 = AtomicU64::new(0);

/* web app owns ⌘N ⌘K ⌘F ⌘, ⌘[ ⌘] ⌃⌘S ⌘digits; those items carry no key */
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
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[
            &MenuItem::with_id(app, TOGGLE_SIDEBAR, "Toggle Sidebar", true, None::<&str>)?,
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
            &PredefinedMenuItem::close_window(app, None)?,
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

fn open_settings(app: &AppHandle) {
    let path = app.state::<Shell>().settings_path.clone();
    let opened = std::process::Command::new("/usr/bin/open")
        .arg("-t")
        .arg(&path)
        .spawn();

    if let Err(error) = opened {
        log::warn!("cannot open {}: {error}", path.display());
    }
}

fn first_waiting(app: &AppHandle) -> Option<ConversationId> {
    let shell = app.state::<Shell>();
    let inner = shell.lock();

    inner
        .tray
        .counts
        .as_ref()?
        .waiting
        .first()
        .map(|item| item.conversation_id)
}

pub fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        OPEN => {
            if let Err(error) = focus_or_open(app) {
                log::warn!("{error}");
            }
        }
        STATUS => {
            if let Some(id) = first_waiting(app) {
                open_chat(app, id);
            }
        }
        NEW_WINDOW => new_window(app),
        QUIT => request_quit(app),
        SETTINGS => open_settings(app),
        ZOOM_IN => zoom(app, Zoom::In),
        ZOOM_OUT => zoom(app, Zoom::Out),
        ZOOM_RESET => zoom(app, Zoom::Reset),
        GO_BACK => page_command(app, "back"),
        GO_FORWARD => page_command(app, "forward"),
        GO_NEW_CHAT => page_command(app, "new-chat"),
        TOGGLE_SIDEBAR => page_command(app, "toggle-sidebar"),
        _ => {}
    }
}
