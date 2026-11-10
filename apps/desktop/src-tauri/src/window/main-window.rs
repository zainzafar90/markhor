use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
#[cfg(target_os = "macos")]
use tauri::{LogicalPosition, TitleBarStyle};

use crate::server::origin::{chat_url, origin_of};
use crate::shell::state::Shell;
use crate::speech::lifecycle::{end_for_window, end_when_destroyed};
use crate::window::chat_delivery::{page_finished, page_started};
use crate::window::external::may_open_outside;
use crate::window::nav::main_windows;
use crate::window::prefs;

const PAGE_BRIDGE: &str = include_str!("page-bridge.js");
const FIRST_ROWS_PROBE: &str = include_str!("first-rows-probe.js");
pub const PROBE_ENV: &str = "MARKHOR_DESKTOP_PROBE";
const LOCAL_PAGE: &str = "index.html";
const LOCAL_URL: &str = "tauri://localhost/index.html";

fn is_local(url: &Url) -> bool {
    url.scheme() == "tauri" || url.host_str() == Some("tauri.localhost")
}

/* only the chosen server and the local page */
fn allowed(app: &AppHandle, url: &Url) -> bool {
    if is_local(url) || url.scheme() == "about" {
        return true;
    }

    let server = app.state::<Shell>().server_origin();

    server.is_some() && origin_of(url.as_str()).ok() == server
}

pub fn open_outside(url: &Url) {
    if !may_open_outside(url) {
        log::warn!("refused to open a {} link", url.scheme());
        return;
    }

    if let Err(error) = std::process::Command::new("/usr/bin/open")
        .arg(url.as_str())
        .spawn()
    {
        log::warn!("cannot open a link in the browser: {error}");
    }
}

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
        .on_navigation(move |url| {
            let allow = allowed(&navigation_app, url);

            if !allow {
                open_outside(url);
            }

            allow
        })
        .on_page_load(move |window, payload| match payload.event() {
            PageLoadEvent::Started => {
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
