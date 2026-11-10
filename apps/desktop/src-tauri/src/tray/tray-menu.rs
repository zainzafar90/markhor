use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Manager, Wry};

use crate::platform::dock_badge::set_dock_badge;
use crate::shell::state::Shell;
use crate::sync::poison_lock::lock;
use crate::tray::state::{IconKind, TrayView, view};
use crate::window::main::PROBE_ENV;
use crate::window::probe::epoch_ms;

pub const OPEN: &str = "tray-open";
pub const UPDATE: &str = "tray-update";
pub const STATUS: &str = "tray-status";
pub const NEW_WINDOW: &str = "tray-new-window";
pub const QUIT: &str = "tray-quit";

/* after the first separator, before Open Markhor */
const UPDATE_INDEX: usize = 4;

const PLAIN: &[u8] = include_bytes!("../../icons/tray-plain.png");
const NEEDS_YOU: &[u8] = include_bytes!("../../icons/tray-needs-you.png");
const OFFLINE: &[u8] = include_bytes!("../../icons/tray-offline.png");

pub struct TrayHandles {
    tray: TrayIcon,
    status: MenuItem<Wry>,
    runs: MenuItem<Wry>,
    server: MenuItem<Wry>,
    menu: Menu<Wry>,
    update: MenuItem<Wry>,
    shown: TrayView,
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
    let initial = view(&app.state::<Shell>().lock().tray);
    let status = MenuItem::with_id(app, STATUS, &initial.status, false, None::<&str>)?;
    let runs = MenuItem::with_id(app, "tray-runs", &initial.runs, false, None::<&str>)?;
    let server = MenuItem::with_id(app, "tray-server", &initial.server, false, None::<&str>)?;
    let update = MenuItem::with_id(
        app,
        UPDATE,
        initial.update.as_deref().unwrap_or_default(),
        true,
        None::<&str>,
    )?;
    let menu = Menu::with_items(
        app,
        &[
            &status,
            &runs,
            &server,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, OPEN, "Open Markhor", true, None::<&str>)?,
            &MenuItem::with_id(app, NEW_WINDOW, "New Window", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, QUIT, "Quit Markhor", true, None::<&str>)?,
        ],
    )?;

    if initial.update.is_some() {
        menu.insert(&update, UPDATE_INDEX)?;
    }

    let tray = TrayIconBuilder::with_id("markhor")
        .icon(icon(initial.icon)?)
        .icon_as_template(true)
        .tooltip("Markhor")
        .menu(&menu)
        .build(app)?;

    app.manage(std::sync::Mutex::new(TrayHandles {
        tray,
        status,
        runs,
        server,
        menu,
        update,
        shown: initial,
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

/* icon, count and labels follow the state */
fn refresh_now(app: &AppHandle) {
    let state = app.state::<Shell>().lock().tray.clone();
    let next = view(&state);
    let handles = app.state::<std::sync::Mutex<TrayHandles>>();
    let mut handles = lock(&handles);
    if handles.shown.status != next.status || handles.shown.runs != next.runs {
        log::info!(
            "menu bar: {} | {} | {}",
            next.status,
            next.runs,
            next.server
        );

        if markhor_contract::env_names::var_os(PROBE_ENV).is_some() {
            println!("menu_bar={:?} epoch_ms={}", next.icon, epoch_ms());
        }
    }

    if handles.shown.title != next.title
        && let Err(error) = set_dock_badge(next.title.as_deref())
    {
        log::warn!("cannot update the dock badge: {error}");
    }

    let result = (|| -> tauri::Result<()> {
        if handles.shown.icon != next.icon {
            handles.tray.set_icon(Some(icon(next.icon)?))?;
            handles.tray.set_icon_as_template(true)?;
        }

        handles.tray.set_title(next.title.as_deref())?;
        handles
            .tray
            .set_tooltip(Some(format!("Markhor: {}", next.status)))?;
        handles.status.set_text(&next.status)?;
        handles.status.set_enabled(next.title.is_some())?;
        handles.runs.set_text(&next.runs)?;
        handles.server.set_text(&next.server)?;
        sync_update(&handles, &next)
    })();

    match result {
        Ok(()) => handles.shown = next,
        Err(error) => log::warn!("cannot update the menu bar item: {error}"),
    }
}

/* menu items cannot hide: insert or remove */
fn sync_update(handles: &TrayHandles, next: &TrayView) -> tauri::Result<()> {
    match (&handles.shown.update, &next.update) {
        (None, Some(text)) => {
            handles.update.set_text(text)?;
            handles.menu.insert(&handles.update, UPDATE_INDEX)
        }
        (Some(_), None) => handles.menu.remove(&handles.update),
        (Some(before), Some(text)) if before != text => handles.update.set_text(text),
        _ => Ok(()),
    }
}
