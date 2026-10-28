use std::path::Path;

use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tokio::sync::oneshot;

use crate::server::choice::pair_candidate;
use crate::server::list::{Offer, add_server, clean_name, host_port, known_now, offer};
use crate::server::origin::origin_of;
use crate::shell::connect::{attach, load_settings};
use crate::shell::settings;
use crate::shell::state::{Phase, Shell};
use crate::window::main::{focus_or_open, show_local};
use crate::window::menu::refresh_app_menu;
use crate::window::server_menu::{ADD_SERVER, origin_in};

pub fn save_new_server(path: &Path, address: &str, name: Option<&str>) -> Result<String, String> {
    let mut loaded = settings::load(path)?;
    let name = add_server(&mut loaded, address, name)?;

    settings::validate(&loaded)?;
    settings::save(path, &loaded)?;
    Ok(name)
}

pub fn offer_for(app: &AppHandle, address: &str) -> Result<Offer, String> {
    let origin = origin_of(address)?;
    let loaded = load_settings(app)?;
    let current = app.state::<Shell>().server_origin();

    Ok(offer(&known_now(&loaded), current.as_deref(), &origin))
}

/* a page asks; only the user adds */
async fn confirm_new(app: &AppHandle, name: &str, origin: &str) -> bool {
    let (answer, reply) = oneshot::channel();

    app.dialog()
        .message(format!(
            "Add {name} ({}) and switch to it?",
            host_port(origin)
        ))
        .title("Add server")
        .kind(MessageDialogKind::Info)
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Add and switch".to_owned(),
            "Cancel".to_owned(),
        ))
        .show(move |yes| {
            let _ = answer.send(yes);
        });

    reply.await.unwrap_or(false)
}

/* probed before anything changes */
pub async fn connect_address(
    app: &AppHandle,
    address: &str,
    name: Option<&str>,
    ask: bool,
) -> Result<(), String> {
    let origin = origin_of(address)?;
    let kind = offer_for(app, address)?;
    let shell = app.state::<Shell>();
    let (mut candidate, pair_url) = pair_candidate(&shell.client, address).await?;

    match &kind {
        Offer::Current => {}
        Offer::Known { name } => candidate.name.clone_from(name),
        Offer::New { .. } => {
            let name = clean_name(name, &origin)?;

            if ask && !confirm_new(app, &name, &origin).await {
                return Err("Switch cancelled.".to_owned());
            }

            candidate.name = save_new_server(&shell.settings_path, address, Some(&name))?;
        }
    }

    if kind != Offer::Current {
        shell.lock().pending_chat = None;
    }

    attach(app, candidate, pair_url);
    Ok(())
}

async fn switch_known_server(app: &AppHandle, origin: &str) -> Result<(), String> {
    if app.state::<Shell>().server_origin().as_deref() == Some(origin) {
        return focus_or_open(app).map(|_| ());
    }

    let loaded = load_settings(app)?;
    let saved = known_now(&loaded)
        .into_iter()
        .find(|item| item.origin == origin)
        .ok_or_else(|| format!("{origin} is not a saved server"))?;
    let shell = app.state::<Shell>();

    pair_candidate(&shell.client, origin).await?;
    shell.lock().pending_chat = None;
    attach(app, saved, None);
    Ok(())
}

/* failure keeps the old server checked */
async fn switch_known(app: AppHandle, origin: String) {
    if let Err(message) = switch_known_server(&app, &origin).await {
        log::warn!("{message}");
        app.dialog()
            .message(message)
            .title("Cannot switch server")
            .kind(MessageDialogKind::Error)
            .show(|_| {});
    }

    refresh_app_menu(&app);
}

fn show_add_server(app: &AppHandle) {
    app.state::<Shell>().lock().phase = Phase::AddServer;

    if let Err(error) = show_local(app) {
        log::error!("{error}");
    }
}

pub fn on_server_menu_event(app: &AppHandle, id: &str) {
    if id == ADD_SERVER {
        return show_add_server(app);
    }

    if let Some(origin) = origin_in(id) {
        tauri::async_runtime::spawn(switch_known(app.clone(), origin.to_owned()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_settings(label: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("zenro-switch-{label}-{}", std::process::id()));
        let path = dir.join(settings::SETTINGS_FILE);

        (dir, path)
    }

    #[test]
    fn a_new_server_is_written_with_its_name_and_the_old_ones_stay() {
        let (dir, path) = temp_settings("new");

        assert_eq!(
            save_new_server(&path, "https://box.ts.net/#pair=c0de", Some("VPS")),
            Ok("VPS".to_owned())
        );

        let servers = settings::load(&path).map(|item| item.servers);
        let urls: Vec<_> = servers
            .iter()
            .flatten()
            .map(|server| server.url.as_str())
            .collect();

        assert_eq!(urls, ["http://127.0.0.1:7420", "https://box.ts.net"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_pairing_code_never_reaches_the_settings_file() {
        let (dir, path) = temp_settings("secret");

        assert!(save_new_server(&path, "https://box.ts.net/#pair=c0de", None).is_ok());
        assert!(
            !std::fs::read_to_string(&path)
                .unwrap_or_default()
                .contains("c0de")
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_bad_name_writes_nothing() {
        let (dir, path) = temp_settings("badname");

        assert!(save_new_server(&path, "https://box.ts.net", Some("a\nb")).is_err());
        assert_eq!(settings::load(&path).map(|item| item.servers.len()), Ok(1));
        let _ = std::fs::remove_dir_all(dir);
    }
}
