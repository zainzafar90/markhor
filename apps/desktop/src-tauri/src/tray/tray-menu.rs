use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Manager, Wry};

use crate::shell::state::Shell;
use crate::tray::state::{IconKind, view};
use crate::window::main::PROBE_ENV;
use crate::window::probe::epoch_ms;

pub const OPEN: &str = "tray-open";
pub const STATUS: &str = "tray-status";
pub const NEW_WINDOW: &str = "tray-new-window";
pub const QUIT: &str = "tray-quit";

const PLAIN: &[u8] = include_bytes!("../../icons/tray-plain.png");
const NEEDS_YOU: &[u8] = include_bytes!("../../icons/tray-needs-you.png");
const OFFLINE: &[u8] = include_bytes!("../../icons/tray-offline.png");

pub struct TrayHandles {
    tray: TrayIcon,
    status: MenuItem<Wry>,
    runs: MenuItem<Wry>,
    server: MenuItem<Wry>,
    shown: IconKind,
}

fn icon(kind: IconKind) -> tauri::Result<Image<'static>> {
    let bytes = match kind {
        IconKind::Plain => PLAIN,
        IconKind::NeedsYou => NEEDS_YOU,
        IconKind::Offline => OFFLINE,
    };

    Image::from_bytes(bytes)
}

pub fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, STATUS, "Looking for a server…", false, None::<&str>)?;
    let runs = MenuItem::with_id(
        app,
        "tray-runs",
        "Active runs: unknown",
        false,
        None::<&str>,
    )?;
    let server = MenuItem::with_id(app, "tray-server", "Server: none", false, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &status,
            &runs,
            &server,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, OPEN, "Open Zenro", true, None::<&str>)?,
            &MenuItem::with_id(app, NEW_WINDOW, "New Window", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, QUIT, "Quit Zenro", true, None::<&str>)?,
        ],
    )?;
    let tray = TrayIconBuilder::with_id("zenro")
        .icon(icon(IconKind::Plain)?)
        .icon_as_template(true)
        .tooltip("Zenro")
        .menu(&menu)
        .build(app)?;

    app.manage(std::sync::Mutex::new(TrayHandles {
        tray,
        status,
        runs,
        server,
        shown: IconKind::Plain,
    }));
    Ok(())
}

/* tray calls block on the main thread */
pub fn refresh_tray(app: &AppHandle) {
    let main = app.clone();

    if let Err(error) = app.run_on_main_thread(move || refresh_now(&main)) {
        log::warn!("cannot update the menu bar item: {error}");
    }
}

/* B7: icon, count and labels follow the state */
fn refresh_now(app: &AppHandle) {
    let state = app.state::<Shell>().lock().tray.clone();
    let next = view(&state);
    let handles = app.state::<std::sync::Mutex<TrayHandles>>();
    let mut handles = handles
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let label = |item: &MenuItem<Wry>| item.text().unwrap_or_default();

    if label(&handles.status) != next.status || label(&handles.runs) != next.runs {
        log::info!(
            "menu bar: {} | {} | {}",
            next.status,
            next.runs,
            next.server
        );

        if std::env::var_os(PROBE_ENV).is_some() {
            println!("menu_bar={:?} epoch_ms={}", next.icon, epoch_ms());
        }
    }

    let result = (|| -> tauri::Result<()> {
        if handles.shown != next.icon {
            handles.tray.set_icon(Some(icon(next.icon)?))?;
            handles.tray.set_icon_as_template(true)?;
        }

        handles.tray.set_title(next.title.as_deref())?;
        handles
            .tray
            .set_tooltip(Some(format!("Zenro: {}", next.status)))?;
        handles.status.set_text(&next.status)?;
        handles.status.set_enabled(next.title.is_some())?;
        handles.runs.set_text(&next.runs)?;
        handles.server.set_text(&next.server)
    })();

    match result {
        Ok(()) => handles.shown = next.icon,
        Err(error) => log::warn!("cannot update the menu bar item: {error}"),
    }
}
