use markhor_contract::ids::ConversationId;
use tauri::menu::MenuEvent;
use tauri::{AppHandle, Manager};

use crate::shell::state::Shell;
use crate::tray::menu::{NEW_WINDOW, OPEN, QUIT, STATUS, UPDATE};
use crate::updates::menu::{CHECK_UPDATES, check_from_menu};
use crate::window::actions::{
    Zoom, close_window, new_window, open_chat, page_command, reload_focused, zoom,
};
use crate::window::main::focus_or_open;
use crate::window::menu::refresh_app_menu;
use crate::window::menu::{
    CLOSE_WINDOW, GO_BACK, GO_FORWARD, GO_NEW_CHAT, RELOAD, SETTINGS, SPELLCHECK, TOGGLE_SIDEBAR,
    ZOOM_IN, ZOOM_OUT, ZOOM_RESET,
};
use crate::window::prefs::{self, Prefs};
use crate::window::quit::request_quit;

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

fn toggle_spellcheck(app: &AppHandle) {
    let result = prefs::read(&app.state::<Shell>()).and_then(|current| {
        prefs::write(
            app,
            Prefs {
                spellcheck: !current.spellcheck,
                ..current
            },
        )
    });

    if let Err(error) = result {
        log::warn!("cannot toggle spellcheck: {error}");
    }

    refresh_app_menu(app);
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
        OPEN | UPDATE => {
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
        CLOSE_WINDOW => close_window(app),
        QUIT => request_quit(app),
        CHECK_UPDATES => check_from_menu(app),
        SETTINGS => open_settings(app),
        SPELLCHECK => toggle_spellcheck(app),
        RELOAD => reload_focused(app),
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
