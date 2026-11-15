use tauri::ipc::CapabilityBuilder;
use tauri::{AppHandle, Manager, Url};

use crate::server::choice::Candidate;
use crate::server::entry::{shell_entry_pattern, shell_pair_url};
use crate::server::origin::{chat_url, origin_of};
use crate::shell::attach_select::{restore, select};
use crate::shell::connect::{fail, set_phase};
use crate::shell::last_server::remember;
use crate::shell::state::{Phase, Shell};
use crate::tray::state::Link;
use crate::window::menu::refresh_app_menu;
use crate::window::nav::show_server;

fn server_capability(id: &str, origin: &str) -> CapabilityBuilder {
    CapabilityBuilder::new(format!("server-{id}"))
        .remote(shell_entry_pattern(origin))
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

/* a link's path is dropped: only the shell root loads */
fn target_for(origin: &str, pair_url: Option<&str>, chat: Option<&str>) -> Result<Url, String> {
    let target = match pair_url {
        Some(link) => shell_pair_url(link)?,
        None => chat_url(origin, chat)?,
    };

    if origin_of(target.as_str())? != origin {
        return Err("the pairing link names another server".to_owned());
    }

    Ok(target)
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
#[path = "server-attach-tests.rs"]
mod tests;
