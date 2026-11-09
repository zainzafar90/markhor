use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::server::choice::{Candidate, Tried, candidates, choose, pair_candidate};
use crate::server::launchd::{kickstart, launchd_origin, launchd_plist};
use crate::server::origin::has_pair_token;
use crate::shell::attach::attach_or_fail;
use crate::shell::settings::{self, DesktopSettings};
use crate::shell::state::{Phase, Shell};
use crate::tray::menu::refresh_tray;
use crate::tray::state::Link;
use crate::window::main::show_local;
use crate::window::nav::main_windows;

const AGENT_WAKE_TRIES: u32 = 5;
const AGENT_WAKE_STEP: Duration = Duration::from_secs(1);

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

/* a cleanly stopped agent stays down otherwise */
async fn wake_agent(
    client: &reqwest::Client,
    list: Vec<Candidate>,
    tried: Vec<Tried>,
) -> Result<Candidate, Vec<Tried>> {
    if let Err(error) = kickstart() {
        log::warn!("cannot start the launchd agent: {error}");
        return Err(tried);
    }

    let mut last = tried;

    for _ in 0..AGENT_WAKE_TRIES {
        tokio::time::sleep(AGENT_WAKE_STEP).await;

        match choose(client, list.clone()).await {
            Ok(candidate) => return Ok(candidate),
            Err(tried) => last = tried,
        }
    }

    Err(last)
}

/* saved servers; starts only the installed agent */
pub async fn connect(app: AppHandle) {
    let ticket = app.state::<Shell>().fence.begin();

    set_phase(&app, Phase::Searching, Link::Searching);

    if main_windows(&app).is_empty()
        && let Err(error) = show_local(&app)
    {
        log::error!("{error}");
    }

    let loaded = match load_settings(&app) {
        Ok(loaded) => loaded,
        Err(message) => return fail(&app, message),
    };
    if let Some((candidate, link)) = env_pairing(&app).await {
        return attach_or_fail(&app, ticket, candidate, link);
    }

    let launchd = loaded.use_launchd_agent.then(launchd_origin).flatten();
    let list = candidates(loaded.last_server.as_deref(), launchd, &loaded.servers);
    let client = app.state::<Shell>().client.clone();

    let launchd_installed = loaded.use_launchd_agent && launchd_plist().is_some();
    let found = match choose(&client, list.clone()).await {
        Err(tried) if launchd_installed => wake_agent(&client, list, tried).await,
        found => found,
    };

    match found {
        Ok(candidate) => attach_or_fail(&app, ticket, candidate, None),
        Err(_) if !app.state::<Shell>().fence.is_current(ticket) => {
            log::info!("a newer server choice replaced this search");
        }
        Err(tried) => {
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
