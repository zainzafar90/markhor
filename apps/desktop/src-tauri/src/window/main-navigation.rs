use tauri::{AppHandle, Manager, Url, WebviewWindow};

use crate::server::entry::is_page_path;
use crate::server::origin::{chat_url, origin_of};
use crate::shell::state::Shell;
use crate::window::external::may_open_outside;

pub fn is_local(url: &Url) -> bool {
    url.scheme() == "tauri" || url.host_str() == Some("tauri.localhost")
}

/* any frame: only the chosen server and the local page */
pub fn allowed(url: &Url, server: Option<&str>) -> bool {
    if is_local(url) || url.scheme() == "about" {
        return true;
    }

    server.is_some() && origin_of(url.as_str()).ok().as_deref() == server
}

/* refused frame loads never reach the browser */
pub fn on_navigation(app: &AppHandle, url: &Url) -> bool {
    let allow = allowed(url, app.state::<Shell>().server_origin().as_deref());

    if !allow {
        log::warn!("refused a {} navigation inside the window", url.scheme());
    }

    allow
}

/* an agent page never stays the main frame */
pub fn leave_page(app: &AppHandle, window: &WebviewWindow, url: &Url) {
    if !is_page_path(url) {
        return;
    }

    log::warn!(
        "window {} loaded an agent page; returning to the chat",
        window.label()
    );

    let back = app
        .state::<Shell>()
        .server_origin()
        .ok_or_else(|| "no server".to_owned())
        .and_then(|origin| chat_url(&origin, None));
    let result = back.and_then(|url| window.navigate(url).map_err(|error| error.to_string()));

    if let Err(error) = result {
        log::warn!("cannot leave the agent page: {error}; closing the window");

        if let Err(error) = window.destroy() {
            log::warn!("cannot close window {}: {error}", window.label());
        }
    }
}

/* user-clicked new windows only */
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

#[cfg(test)]
mod tests {
    use super::*;

    fn allows(text: &str) -> bool {
        Url::parse(text).is_ok_and(|url| allowed(&url, Some("http://127.0.0.1:7420")))
    }

    #[test]
    fn frames_stay_on_the_server_or_the_local_page() {
        for text in [
            "http://127.0.0.1:7420/?c=1",
            "http://127.0.0.1:7420/page/abc/content",
            "tauri://localhost/index.html",
            "about:blank",
        ] {
            assert!(allows(text), "{text}");
        }

        for text in [
            "https://example.com/?data=secret",
            "http://127.0.0.1:7421/",
            "mailto:a@b.co",
            "vscode://file/a.ts",
        ] {
            assert!(!allows(text), "{text}");
        }

        assert!(!Url::parse("http://127.0.0.1:7420/").is_ok_and(|url| allowed(&url, None)));
    }

    #[test]
    fn refused_navigations_never_open_the_browser() {
        let source = include_str!("main-navigation.rs");
        let handler = source
            .split("pub fn on_navigation")
            .nth(1)
            .unwrap_or_default();
        let handler = handler.split("\n}\n").next().unwrap_or_default();

        assert!(!handler.contains("open_outside"), "{handler}");
    }
}
