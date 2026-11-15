use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
#[cfg(target_os = "macos")]
use tauri::{LogicalPosition, TitleBarStyle};

use crate::server::origin::{chat_url, origin_of};
use crate::shell::state::Shell;
use crate::speech::lifecycle::{end_for_window, end_when_destroyed};
use crate::window::chat_delivery::{page_finished, page_started};
use crate::window::nav::main_windows;
use crate::window::navigation::{is_local, leave_page, on_navigation, open_outside};
use crate::window::prefs;

use crate::window::bridge_source::PAGE_BRIDGE;
const FIRST_ROWS_PROBE: &str = include_str!("first-rows-probe.js");
const RTC_GUARD: &str = include_str!("page-rtc-guard.js");
pub const PROBE_ENV: &str = "MARKHOR_DESKTOP_PROBE";
const LOCAL_PAGE: &str = "index.html";
const LOCAL_URL: &str = "tauri://localhost/index.html";

type Builder<'a> = WebviewWindowBuilder<'a, tauri::Wry, AppHandle>;

/* content under bar; page reserves room */
#[cfg(target_os = "macos")]
fn unified_title_bar(builder: Builder<'_>) -> Builder<'_> {
    builder
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        /* y sets bar height, so lights centre */
        .traffic_light_position(LogicalPosition::new(16.0, 23.5))
}

#[cfg(not(target_os = "macos"))]
fn unified_title_bar(builder: Builder<'_>) -> Builder<'_> {
    builder
}

pub fn local_page() -> WebviewUrl {
    WebviewUrl::App(LOCAL_PAGE.into())
}

pub fn open_window(app: &AppHandle, url: WebviewUrl) -> Result<WebviewWindow, String> {
    let label = {
        let shell = app.state::<Shell>();
        let mut inner = shell.lock();

        inner.windows_opened += 1;
        format!("main-{}", inner.windows_opened)
    };
    let navigation_app = app.clone();
    let page_app = app.clone();
    let builder = WebviewWindowBuilder::new(app, label, url)
        .title("Markhor")
        .inner_size(1200.0, 800.0)
        .min_inner_size(480.0, 360.0)
        .initialization_script(PAGE_BRIDGE)
        .initialization_script_for_all_frames(RTC_GUARD)
        .on_navigation(move |url| on_navigation(&navigation_app, url))
        .on_page_load(move |window, payload| match payload.event() {
            PageLoadEvent::Started => {
                leave_page(&page_app, &window, payload.url());
                end_for_window(&page_app, window.label());
                page_started(&page_app, window.label());
            }
            PageLoadEvent::Finished => page_finished(&page_app, &window),
        })
        .on_new_window(|url, _features| {
            open_outside(&url);
            NewWindowResponse::Deny
        });

    let mut builder = unified_title_bar(builder);

    if markhor_contract::env_names::var_os(PROBE_ENV).is_some() {
        builder = builder.initialization_script(FIRST_ROWS_PROBE);
    }

    builder = builder.initialization_script(prefs::init_script(prefs::spellcheck_on(app)));
    let window = builder
        .build()
        .map_err(|error| format!("cannot open a window: {error}"))?;
    end_when_destroyed(app, &window);
    #[cfg(target_os = "macos")]
    crate::window::content_rules::install(&window);

    let zoom = app.state::<Shell>().lock().zoom;

    if zoom != 1.0 {
        report(&window, "zoom", window.set_zoom(zoom));
    }

    Ok(window)
}

pub fn windows(app: &AppHandle) -> Vec<WebviewWindow> {
    app.webview_windows().into_values().collect()
}

pub fn report(window: &WebviewWindow, action: &str, result: tauri::Result<()>) {
    if let Err(error) = result {
        log::warn!("window {}: cannot {action}: {error}", window.label());
    }
}

pub fn focus(window: &WebviewWindow) {
    report(window, "unminimize", window.unminimize());
    report(window, "show", window.show());
    report(window, "focus", window.set_focus());
}

pub fn shows_server(window: &WebviewWindow, origin: &str) -> bool {
    window
        .url()
        .ok()
        .and_then(|url| origin_of(url.as_str()).ok())
        .is_some_and(|current| current == origin)
}

pub fn show_local(app: &AppHandle) -> Result<(), String> {
    let list = main_windows(app);
    let local_url =
        Url::parse(LOCAL_URL).map_err(|error| format!("bad local page {LOCAL_URL}: {error}"))?;

    if list.is_empty() {
        let window = open_window(app, local_page())?;

        focus(&window);
        return Ok(());
    }

    for window in &list {
        let local = window.url().ok().is_some_and(|url| is_local(&url));

        if local {
            report(
                window,
                "refresh",
                window.eval("window.markhorLocal?.refresh()"),
            );
        } else {
            report(window, "load", window.navigate(local_url.clone()));
        }
    }

    Ok(())
}

/* tray, dock, second launch: one window forward */
pub fn focus_or_open(app: &AppHandle) -> Result<WebviewWindow, String> {
    if let Some(window) = main_windows(app).into_iter().next() {
        focus(&window);
        return Ok(window);
    }

    let shell = app.state::<Shell>();
    let url = match shell.server_origin() {
        Some(origin) => {
            let chat = shell.lock().pending_chat.take();

            WebviewUrl::External(chat_url(&origin, chat.as_deref())?)
        }
        None => local_page(),
    };
    let window = open_window(app, url)?;

    focus(&window);
    Ok(window)
}
