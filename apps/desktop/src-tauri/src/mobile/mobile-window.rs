use tauri::ipc::CapabilityBuilder;
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

use crate::mobile::keychain;
use crate::mobile::seed::{needs_seed, seeded};
use crate::mobile::state::MobileState;
use crate::server::origin::{chat_url, origin_of};

pub const MAIN: &str = "main";
const PAGE_BRIDGE: &str = include_str!("mobile-bridge.js");

fn is_local(url: &Url) -> bool {
    url.scheme() == "tauri" || url.host_str() == Some("tauri.localhost") || url.scheme() == "about"
}

pub fn open_outside(app: &AppHandle, url: &Url) {
    if !matches!(url.scheme(), "http" | "https" | "mailto") {
        log::warn!("refused to open a {} link", url.scheme());
        return;
    }

    if let Err(error) = app.opener().open_url(url.as_str(), None::<&str>) {
        log::warn!("cannot open a link in Safari: {error}");
    }
}

/* the saved token rides in as a one-time fragment */
fn with_saved_token(origin: &str, url: Url) -> Url {
    match keychain::read_token(origin) {
        Some(token) if needs_seed(&url) => seeded(&url, &token),
        _ => url,
    }
}

pub fn server_url(origin: &str) -> Result<Url, String> {
    chat_url(origin, None).map(|url| with_saved_token(origin, url))
}

/* navigations to the paired server stay; the rest leave for Safari */
fn decide(app: &AppHandle, url: &Url) -> bool {
    if is_local(url) {
        return true;
    }

    let paired = app.state::<MobileState>().origin();
    let Some(origin) =
        paired.filter(|origin| origin_of(url.as_str()).ok().as_ref() == Some(origin))
    else {
        open_outside(app, url);
        return false;
    };

    if !needs_seed(url) || keychain::read_token(&origin).is_none() {
        return true;
    }

    let retry = with_saved_token(&origin, url.clone());
    let app = app.clone();

    tauri::async_runtime::spawn(async move {
        if let Err(error) = navigate(&app, retry) {
            log::warn!("{error}");
        }
    });
    false
}

pub fn navigate(app: &AppHandle, url: Url) -> Result<(), String> {
    let window = app
        .get_webview_window(MAIN)
        .ok_or_else(|| "the app window is missing".to_owned())?;

    window
        .navigate(url)
        .map_err(|error| format!("cannot load the page: {error}"))
}

pub fn open_main(app: &AppHandle, start: WebviewUrl) -> Result<WebviewWindow, String> {
    let navigation_app = app.clone();
    let popup_app = app.clone();

    WebviewWindowBuilder::new(app, MAIN, start)
        .initialization_script(PAGE_BRIDGE)
        .on_navigation(move |url| decide(&navigation_app, url))
        .on_new_window(move |url, _features| {
            open_outside(&popup_app, &url);
            NewWindowResponse::Deny
        })
        .build()
        .map_err(|error| format!("cannot open the app window: {error}"))
}

/* only this exact origin may call the page commands */
pub fn allow_server_page(app: &AppHandle, origin: &str) -> Result<(), String> {
    if !app.state::<MobileState>().first_allow(origin) {
        return Ok(());
    }

    let id: String = origin
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let capability = CapabilityBuilder::new(format!("server-{id}"))
        .remote(format!("{origin}/*"))
        .window(MAIN)
        .permission("allow-mobile-page-token")
        .permission("allow-haptic");

    app.add_capability(capability)
        .map_err(|error| format!("cannot allow {origin} to report: {error}"))
}
