use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, State, Webview};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::shell::settings;
use crate::shell::state::Shell;
use crate::speech::commands::from_server_page;
use crate::sync::poison_lock::lock;
use crate::updates::config::{UpdaterReady, resolve};
use crate::updates::state::{
    UpdateState, begin_download, can_check, failed, finish_check, finish_download,
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(10 * 60);

pub struct UpdaterHandle {
    state: Mutex<UpdateState>,
    offered: Mutex<Option<Update>>,
}

impl Default for UpdaterHandle {
    fn default() -> Self {
        Self {
            state: Mutex::new(UpdateState::Idle),
            offered: Mutex::new(None),
        }
    }
}

pub(super) fn ready_config(shell: &Shell) -> Result<Option<UpdaterReady>, String> {
    let loaded = settings::load(&shell.settings_path)?;

    resolve(loaded.updater.as_ref())
}

fn page_only(webview: &Webview, shell: &Shell) -> Result<(), String> {
    if from_server_page(webview, shell) {
        return Ok(());
    }

    Err("updates are only for Markhor's own page".to_owned())
}

fn visible_state(handle: &UpdaterHandle, shell: &Shell) -> UpdateState {
    match ready_config(shell) {
        Ok(None) => UpdateState::NotSetUp,
        Err(reason) => failed("Updates are set up wrongly", &reason),
        Ok(Some(_)) => lock(&handle.state).clone(),
    }
}

async fn find_update(app: &AppHandle, ready: UpdaterReady) -> Result<Option<Update>, String> {
    let updater = app
        .updater_builder()
        .pubkey(ready.pubkey)
        .endpoints(vec![ready.endpoint])
        .map_err(|error| error.to_string())?
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(|error| error.to_string())?;

    updater.check().await.map_err(|error| error.to_string())
}

pub(super) fn begin_check(handle: &UpdaterHandle) -> Result<(), String> {
    let mut state = lock(&handle.state);

    can_check(&state)?;
    *state = UpdateState::Checking;
    Ok(())
}

pub(super) async fn run_check(
    app: &AppHandle,
    handle: &UpdaterHandle,
    ready: UpdaterReady,
) -> UpdateState {
    let found = find_update(app, ready).await;
    let summary = found
        .as_ref()
        .map(|update| update.as_ref().map(|u| (u.version.clone(), u.body.clone())))
        .map_err(Clone::clone);

    *lock(&handle.offered) = found.ok().flatten();

    let next = finish_check(summary);

    *lock(&handle.state) = next.clone();
    next
}

/* once at launch; silent when not set up */
pub async fn launch_check(app: AppHandle, handle: &UpdaterHandle, shell: &Shell) {
    match ready_config(shell) {
        Ok(Some(ready)) if begin_check(handle).is_ok() => {
            run_check(&app, handle, ready).await;
        }
        Ok(_) => {}
        Err(reason) => log::warn!("updates are off: {reason}"),
    }
}

#[tauri::command]
pub fn updater_state(
    webview: Webview,
    shell: State<'_, Shell>,
    handle: State<'_, UpdaterHandle>,
) -> Result<UpdateState, String> {
    page_only(&webview, &shell)?;
    Ok(visible_state(&handle, &shell))
}

#[tauri::command]
pub async fn updater_check(
    app: AppHandle,
    webview: Webview,
    shell: State<'_, Shell>,
    handle: State<'_, UpdaterHandle>,
) -> Result<UpdateState, String> {
    page_only(&webview, &shell)?;

    let Some(ready) = ready_config(&shell)? else {
        return Ok(UpdateState::NotSetUp);
    };

    begin_check(&handle)?;
    Ok(run_check(&app, &handle, ready).await)
}

/* user click only */
#[tauri::command]
pub async fn updater_install(
    webview: Webview,
    shell: State<'_, Shell>,
    handle: State<'_, UpdaterHandle>,
) -> Result<UpdateState, String> {
    page_only(&webview, &shell)?;
    ready_config(&shell)?.ok_or("updates are not set up")?;

    let (version, mut update) = {
        let mut state = lock(&handle.state);
        let next = begin_download(&state)?;
        let update = lock(&handle.offered)
            .take()
            .ok_or("the update is gone; check again")?;
        let UpdateState::Downloading { version } = &next else {
            return Err("there is no update to install".to_owned());
        };
        let version = version.clone();

        *state = next;
        (version, update)
    };

    /* plugin default is no timeout */
    update.timeout = Some(DOWNLOAD_TIMEOUT);

    let done = update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|error| error.to_string());
    let next = finish_download(&version, done);

    *lock(&handle.state) = next.clone();
    Ok(next)
}

#[tauri::command]
pub fn updater_restart(
    app: AppHandle,
    webview: Webview,
    shell: State<'_, Shell>,
    handle: State<'_, UpdaterHandle>,
) -> Result<(), String> {
    page_only(&webview, &shell)?;

    if !matches!(*lock(&handle.state), UpdateState::Ready { .. }) {
        return Err("no update is waiting to finish".to_owned());
    }

    app.restart()
}
