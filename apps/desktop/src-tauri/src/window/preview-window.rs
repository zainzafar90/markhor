use std::sync::atomic::{AtomicU32, Ordering};

use tauri::webview::{NewWindowResponse, PermissionKind, PermissionResponse};
use tauri::{AppHandle, State, Url, Webview, WebviewUrl, WebviewWindowBuilder};

use crate::shell::state::Shell;
use crate::speech::commands::from_server_page;
use crate::window::main::open_outside;

/* denies capture and notifications */
const DENY_PERMISSIONS: &str = include_str!("preview-window-deny.js");
const ENTER_PATHS: [&str; 2] = ["/__markhor/enter", "/__zenro/enter"];
const TICKET_LEN: usize = 32;
const FIRST_PORT: u16 = 1024;

static OPENED: AtomicU32 = AtomicU32::new(0);

pub fn check_preview_url(server_origin: &str, text: &str) -> Result<Url, String> {
    let server = Url::parse(server_origin).map_err(|_| "the server address is unusable")?;
    let url = Url::parse(text).map_err(|_| "that is not a preview address")?;
    let ticket = url.query().and_then(|query| query.strip_prefix("ticket="));
    let ticket_ok = ticket.is_some_and(|value| {
        value.len() == TICKET_LEN && value.bytes().all(|byte| byte.is_ascii_hexdigit())
    });

    if url.scheme() != "http" || url.host_str() != server.host_str() {
        return Err("a preview opens only on the server's own host over http".to_owned());
    }

    if !url.username().is_empty() || url.password().is_some() || url.fragment().is_some() {
        return Err("a preview address has no user name or fragment".to_owned());
    }

    match url.port() {
        Some(port) if port >= FIRST_PORT && Some(port) != server.port_or_known_default() => {}
        _ => return Err("a preview has a port of its own".to_owned()),
    }

    if !ENTER_PATHS.contains(&url.path()) || !ticket_ok {
        return Err("only a preview sign-in address opens".to_owned());
    }

    Ok(url)
}

/* the native answer to every capture, location or notification request */
fn refuse_permission(_kind: PermissionKind) -> PermissionResponse {
    PermissionResponse::Deny
}

/* no bridge, no commands, no downloads */
pub fn open_preview_window(app: &AppHandle, url: Url) -> Result<(), String> {
    let label = format!("preview-{}", OPENED.fetch_add(1, Ordering::Relaxed) + 1);

    WebviewWindowBuilder::new(app, label, WebviewUrl::External(url))
        .title("Markhor preview")
        .inner_size(1100.0, 800.0)
        .min_inner_size(360.0, 360.0)
        .initialization_script_for_all_frames(DENY_PERMISSIONS)
        .on_permission_request(|_, kind| refuse_permission(kind))
        .on_navigation(|url| matches!(url.scheme(), "http" | "https"))
        .on_new_window(|url, _features| {
            open_outside(&url);
            NewWindowResponse::Deny
        })
        .on_download(|_webview, _event| false)
        .build()
        .map(|_| ())
        .map_err(|error| format!("cannot open the preview window: {error}"))
}

#[tauri::command]
pub fn preview_pop_out(
    app: AppHandle,
    webview: Webview,
    shell: State<'_, Shell>,
    url: String,
) -> Result<(), String> {
    if !from_server_page(&webview, &shell) {
        return Err("previews pop out only from Markhor's own page".to_owned());
    }

    let server = shell
        .server_origin()
        .ok_or_else(|| "no server is chosen".to_owned())?;
    let target = check_preview_url(&server, &url)?;

    open_preview_window(&app, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SERVER: &str = "http://100.64.0.9:7420";
    const TICKET: &str = "0123456789abcdef0123456789abcdef";

    fn check(text: &str) -> Result<Url, String> {
        check_preview_url(SERVER, text)
    }

    #[test]
    fn the_native_delegate_refuses_every_kind_of_request() {
        for kind in [
            PermissionKind::Microphone,
            PermissionKind::Camera,
            PermissionKind::DisplayCapture,
            PermissionKind::Geolocation,
            PermissionKind::Notifications,
            PermissionKind::Other,
        ] {
            assert_eq!(refuse_permission(kind), PermissionResponse::Deny);
        }
    }

    #[test]
    fn the_old_zenro_sign_in_path_still_opens() {
        let url = check(&format!(
            "http://100.64.0.9:41233/__zenro/enter?ticket={TICKET}"
        ));

        assert!(url.is_ok());
    }

    #[test]
    fn a_sign_in_address_on_the_servers_host_and_another_port_opens() {
        let url = check(&format!(
            "http://100.64.0.9:41233/__markhor/enter?ticket={TICKET}"
        ))
        .unwrap();

        assert_eq!(url.port(), Some(41233));
    }

    #[test]
    fn another_host_the_servers_own_port_and_low_ports_are_refused() {
        for text in [
            format!("http://evil.example:41233/__markhor/enter?ticket={TICKET}"),
            format!("http://100.64.0.9:7420/__markhor/enter?ticket={TICKET}"),
            format!("http://100.64.0.9:80/__markhor/enter?ticket={TICKET}"),
            format!("http://100.64.0.9/__markhor/enter?ticket={TICKET}"),
            format!("https://100.64.0.9:41233/__markhor/enter?ticket={TICKET}"),
        ] {
            assert!(check(&text).is_err(), "{text}");
        }
    }

    #[test]
    fn anything_but_the_sign_in_path_with_a_whole_ticket_is_refused() {
        for text in [
            "http://100.64.0.9:41233/".to_owned(),
            "http://100.64.0.9:41233/other?ticket=0123456789abcdef0123456789abcdef".to_owned(),
            "http://100.64.0.9:41233/__markhor/enter".to_owned(),
            "http://100.64.0.9:41233/__markhor/enter?ticket=short".to_owned(),
            format!("http://100.64.0.9:41233/__markhor/enter?ticket={TICKET}&x=1"),
            format!("http://100.64.0.9:41233/__markhor/enter?ticket={TICKET}#top"),
            format!("http://user:pw@100.64.0.9:41233/__markhor/enter?ticket={TICKET}"),
            "javascript:alert(1)".to_owned(),
        ] {
            assert!(check(&text).is_err(), "{text}");
        }
    }

    #[test]
    fn the_preview_window_is_built_without_the_page_bridge_or_any_command_grant() {
        let source = include_str!("preview-window.rs");
        let code = source.split("#[cfg(test)]").next().unwrap_or_default();

        assert!(!code.contains(&["PAGE", "BRIDGE"].join("_")));
        assert!(!code.contains("add_capability"));
        assert!(code.contains("on_download(|_webview, _event| false)"));
        assert!(code.contains("matches!(url.scheme(), \"http\" | \"https\")"));
    }

    #[test]
    fn the_pop_out_command_is_wired_into_the_bridge_build_handler_and_capability() {
        let bridge = include_str!("page-bridge.js");
        let build = include_str!("../../build.rs");
        let app = include_str!("../desktop-app.rs");
        let connect = include_str!("../shell/server-attach.rs");

        assert!(bridge.contains("\"preview_pop_out\""));
        assert!(build.contains("\"preview_pop_out\""));
        assert!(app.contains("preview_pop_out"));
        assert!(connect.contains("\"allow-preview-pop-out\""));
    }
}
