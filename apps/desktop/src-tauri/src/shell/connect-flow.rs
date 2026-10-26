use std::sync::atomic::{AtomicBool, Ordering};

use tauri::ipc::CapabilityBuilder;
use tauri::{AppHandle, Manager, Url};

use crate::platform::keychain;
use crate::server::choice::{Candidate, candidates, choose, pair_candidate};
use crate::server::launchd::{launchd_origin, launchd_plist};
use crate::server::origin::{chat_url, has_pair_token};
use crate::shell::settings::{self, DesktopSettings};
use crate::shell::state::{Phase, Shell};
use crate::tray::menu::refresh_tray;
use crate::tray::state::Link;
use crate::window::main::{show_local, show_server};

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
const PAIR_ENV: &str = "ZENRO_DESKTOP_PAIR";
static PAIR_TAKEN: AtomicBool = AtomicBool::new(false);

async fn env_pairing(app: &AppHandle) -> Option<(Candidate, Option<String>)> {
    if PAIR_TAKEN.swap(true, Ordering::SeqCst) {
        return None;
    }

    let link = std::env::var(PAIR_ENV)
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
        return attach(&app, candidate, link);
    }

    let launchd = loaded.use_launchd_agent.then(launchd_origin).flatten();
    let list = candidates(loaded.last_server.as_deref(), launchd, &loaded.servers);
    let client = app.state::<Shell>().client.clone();

    match choose(&client, list).await {
        Ok(candidate) => attach(&app, candidate, None),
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
    let capability = CapabilityBuilder::new(format!("server-{id}"))
        .remote(format!("{origin}/*"))
        .window("*")
        .permission("allow-shell-page-token")
        .permission("allow-shell-first-rows")
        .permission("allow-dictation-start")
        .permission("allow-dictation-stop")
        .permission("allow-dictation-cancel")
        .permission("allow-dictation-languages")
        .permission("allow-dictation-open-settings")
        .permission("allow-speech-speak")
        .permission("allow-speech-pause")
        .permission("allow-speech-resume")
        .permission("allow-speech-stop")
        .permission("allow-preview-pop-out");

    app.add_capability(capability)
        .map_err(|error| format!("cannot allow {origin} to report: {error}"))?;
    shell.lock().allowed_origins.push(origin.to_owned());
    Ok(())
}

fn remember(app: &AppHandle, origin: &str) {
    let path = app.state::<Shell>().settings_path.clone();
    let result = settings::load(&path).and_then(|mut loaded| {
        if loaded.last_server.as_deref() == Some(origin) {
            return Ok(());
        }

        loaded.last_server = Some(origin.to_owned());
        settings::save(&path, &loaded)
    });

    if let Err(error) = result {
        log::warn!("cannot remember the last server: {error}");
    }
}

/* pair_url carries #token= and is only navigated */
pub fn attach(app: &AppHandle, candidate: Candidate, pair_url: Option<String>) {
    let origin = candidate.origin.clone();

    log::info!("using {} at {origin}", candidate.name);

    if let Err(error) = allow_server_page(app, &origin) {
        return fail(app, error);
    }

    remember(app, &origin);

    let shell = app.state::<Shell>();
    let (chat, keychain_on) = {
        let mut inner = shell.lock();

        inner.server = Some(candidate.clone());
        inner.tray.server = Some(candidate.name.clone());
        (inner.pending_chat.take(), inner.keychain_tokens)
    };
    let saved_token = keychain_on.then(|| keychain::read(&origin)).flatten();

    shell.tracker.set(|input| {
        let same = input.origin.as_deref() == Some(origin.as_str());

        input.origin = Some(origin.clone());
        input.token = if same {
            input.token.take().or(saved_token)
        } else {
            saved_token
        };
        input.token_missing = false;
        true
    });
    set_phase(app, Phase::Connected, Link::Searching);

    let target = match pair_url {
        Some(link) => Url::parse(&link).map_err(|_| "the pairing link is not a URL".to_owned()),
        None => chat_url(&origin, chat.as_deref()),
    };

    if let Err(error) = target.and_then(|url| show_server(app, url)) {
        fail(app, error);
    }
}
