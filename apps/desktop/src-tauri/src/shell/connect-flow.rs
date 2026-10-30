use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager};

use crate::server::choice::{Candidate, candidates, choose, pair_candidate};
use crate::server::launchd::{launchd_origin, launchd_plist};
use crate::server::origin::has_pair_token;
use crate::shell::attach::attach_or_fail;
use crate::shell::settings::{self, DesktopSettings};
use crate::shell::state::{Phase, Shell};
use crate::tray::menu::refresh_tray;
use crate::tray::state::Link;
use crate::window::main::show_local;

pub fn set_phase(app: &AppHandle, phase: Phase, link: Link) {
    {
        let shell = app.state::<Shell>();
        let mut inner = shell.lock();

        inner.phase = phase;
        inner.tray.link = link;
    }

    refresh_tray(app);
}

pub fn fail(app: &AppHandle, message: String) {
    log::warn!("{message}");
    set_phase(app, Phase::Failed { message }, Link::NoServer);

    if let Err(error) = show_local(app) {
        log::error!("{error}");
    }
}

pub fn load_settings(app: &AppHandle) -> Result<DesktopSettings, String> {
    let shell = app.state::<Shell>();
    let loaded = settings::load(&shell.settings_path)?;

    shell.lock().keychain_tokens = loaded.keychain_tokens;
    Ok(loaded)
}

/* automation hook; read once, never logged */
const PAIR_ENV: &str = "MARKHOR_DESKTOP_PAIR";
static PAIR_TAKEN: AtomicBool = AtomicBool::new(false);

async fn env_pairing(app: &AppHandle) -> Option<(Candidate, Option<String>)> {
    if PAIR_TAKEN.swap(true, Ordering::SeqCst) {
        return None;
    }

    let link = markhor_contract::env_names::var(PAIR_ENV)
        .ok()
        .filter(|link| has_pair_token(link))?;
    let client = app.state::<Shell>().client.clone();

    pair_candidate(&client, &link)
        .await
        .map_err(|error| log::warn!("{PAIR_ENV}: {error}"))
        .ok()
}

/* B2: try saved servers; start nothing by itself */
pub async fn connect(app: AppHandle) {
    set_phase(&app, Phase::Searching, Link::Searching);

    let loaded = match load_settings(&app) {
        Ok(loaded) => loaded,
        Err(message) => return fail(&app, message),
    };
    if let Some((candidate, link)) = env_pairing(&app).await {
        return attach_or_fail(&app, candidate, link);
    }

    let launchd = loaded.use_launchd_agent.then(launchd_origin).flatten();
    let list = candidates(loaded.last_server.as_deref(), launchd, &loaded.servers);
    let client = app.state::<Shell>().client.clone();

    match choose(&client, list).await {
        Ok(candidate) => attach_or_fail(&app, candidate, None),
        Err(tried) => {
            let launchd_installed = loaded.use_launchd_agent && launchd_plist().is_some();
            let phase = Phase::NoServer {
                tried,
                can_start: loaded.local_server.allowed && !launchd_installed,
                launchd_installed,
                bind: loaded.local_server.bind.clone(),
            };

            set_phase(&app, phase, Link::NoServer);

            if let Err(error) = show_local(&app) {
                log::error!("{error}");
            }
        }
    }
}
