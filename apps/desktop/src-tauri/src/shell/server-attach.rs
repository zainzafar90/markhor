use tauri::ipc::CapabilityBuilder;
use tauri::{AppHandle, Manager, Url};

use crate::server::choice::Candidate;
use crate::server::origin::chat_url;
use crate::shell::attach_select::{restore, select};
use crate::shell::connect::{fail, set_phase};
use crate::shell::last_server::remember;
use crate::shell::state::{Phase, Shell};
use crate::tray::state::Link;
use crate::window::menu::refresh_app_menu;
use crate::window::nav::show_server;

fn server_capability(id: &str, origin: &str) -> CapabilityBuilder {
    CapabilityBuilder::new(format!("server-{id}"))
        .remote(format!("{origin}/*"))
        .window("main-*")
        .permission("allow-shell-page-token")
        .permission("allow-shell-token-read")
        .permission("allow-shell-token-save")
        .permission("allow-shell-first-rows")
        .permission("allow-shell-global-shortcut")
        .permission("allow-dictation-start")
        .permission("allow-dictation-stop")
        .permission("allow-dictation-cancel")
        .permission("allow-dictation-languages")
        .permission("allow-dictation-open-settings")
        .permission("allow-speech-speak")
        .permission("allow-speech-pause")
        .permission("allow-speech-resume")
        .permission("allow-speech-stop")
        .permission("allow-preview-pop-out")
        .permission("allow-folder-reveal")
        .permission("allow-screen-capture-window")
        .permission("allow-editor-open")
        .permission("allow-editors-installed")
        .permission("allow-shell-shortcuts-read")
        .permission("allow-shell-shortcuts-write")
        .permission("allow-shell-shortcuts-hydrate")
        .permission("allow-desktop-prefs-read")
        .permission("allow-desktop-prefs-write")
        .permission("allow-cli-shim-state")
        .permission("allow-cli-shim-install")
        .permission("allow-cli-shim-remove")
        .permission("allow-updater-state")
        .permission("allow-updater-check")
        .permission("allow-updater-install")
        .permission("allow-updater-restart")
        .permission("core:window:allow-start-dragging")
        .permission("core:window:allow-internal-toggle-maximize")
}

/* only this server's pages may report */
fn allow_server_page(app: &AppHandle, origin: &str) -> Result<(), String> {
    let shell = app.state::<Shell>();

    if shell
        .lock()
        .allowed_origins
        .iter()
        .any(|known| known == origin)
    {
        return Ok(());
    }

    let id: String = origin
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    app.add_capability(server_capability(&id, origin))
        .map_err(|error| format!("cannot allow {origin} to report: {error}"))?;
    shell.lock().allowed_origins.push(origin.to_owned());
    Ok(())
}

fn target_for(origin: &str, pair_url: Option<&str>, chat: Option<&str>) -> Result<Url, String> {
    match pair_url {
        Some(link) => Url::parse(link).map_err(|_| "the pairing link is not a URL".to_owned()),
        None => chat_url(origin, chat),
    }
}

/* pair_url carries #token= and is only navigated */
pub fn attach(
    app: &AppHandle,
    candidate: Candidate,
    pair_url: Option<String>,
) -> Result<(), String> {
    let origin = candidate.origin.clone();

    log::info!("using {} at {origin}", candidate.name);
    allow_server_page(app, &origin)?;

    let before = select(&app.state::<Shell>(), &candidate, &origin);
    let target = target_for(&origin, pair_url.as_deref(), before.chat.as_deref());

    set_phase(app, Phase::Connected, Link::Searching);
    refresh_app_menu(app);

    match target.and_then(|url| show_server(app, url, pair_url.is_some())) {
        Ok(()) => {
            remember(app, &origin);
            Ok(())
        }
        Err(error) => {
            restore(app, before);
            Err(error)
        }
    }
}

/* a stale ticket attaches and fails nothing */
pub fn attach_or_fail(
    app: &AppHandle,
    ticket: u64,
    candidate: Candidate,
    pair_url: Option<String>,
) {
    let fence = &app.state::<Shell>().fence;

    if !fence.if_current(ticket, || {
        if let Err(error) = attach(app, candidate, pair_url) {
            fail(app, error);
        }
    }) {
        log::info!("a newer server choice replaced this connection");
    }
}

#[cfg(test)]
mod tests {
    use super::server_capability;
    use tauri::ipc::RuntimeCapability;

    #[test]
    fn page_capabilities_reach_only_main_windows() {
        let tauri::utils::acl::capability::CapabilityFile::Capability(capability) =
            server_capability("x", "https://server.test").build()
        else {
            panic!("expected one remote capability");
        };
        let local = include_str!("../../capabilities/local-page.json");

        assert_eq!(capability.windows, ["main-*"]);
        assert!(local.contains(r#""windows": ["main-*"]"#));
    }

    #[test]
    fn server_pages_get_no_switch_power() {
        let attach = include_str!("server-attach.rs");
        let bridge = crate::window::bridge_source::PAGE_BRIDGE;
        let build = include_str!("../../build.rs");

        for word in ["offer", "switch"] {
            assert!(!attach.contains(&format!(".permission(\"allow-shell-{word}")));
            assert!(!bridge.contains(&format!("shell_{word}")));
            assert!(!build.contains(&format!("\"shell_{word}")));
        }
    }
}
