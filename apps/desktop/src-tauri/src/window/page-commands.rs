use tauri::{AppHandle, State, Webview};

use crate::platform::keychain;
use crate::server::origin::origin_of;
use crate::shell::connect::connect;
use crate::shell::own::start_own;
use crate::shell::settings;
use crate::shell::state::{Phase, Shell};
use crate::shell::switch::connect_address;
use crate::window::main::PROBE_ENV;
use crate::window::nav::load_followers;

/* tokens only from the server's own page */
#[tauri::command]
pub fn shell_page_token(
    app: AppHandle,
    webview: Webview,
    shell: State<'_, Shell>,
    token: Option<String>,
) {
    let page = webview
        .url()
        .ok()
        .and_then(|url| origin_of(url.as_str()).ok());
    let Some(origin) = shell
        .server_origin()
        .filter(|origin| page.as_ref() == Some(origin))
    else {
        return;
    };
    let token = token
        .map(|token| token.trim().to_owned())
        .filter(|token| !token.is_empty());

    if shell.lock().keychain_tokens
        && let Some(token) = &token
    {
        keychain::store(&origin, token);
    }

    let stored = token.is_some();

    shell.tracker.set(|input| {
        let unchanged = input.token == token && input.token_missing == token.is_none();

        if input.origin.as_deref() != Some(origin.as_str()) || unchanged {
            return false;
        }

        input.token_missing = token.is_none();
        input.token = token;
        true
    });

    if stored {
        load_followers(&app, &origin);
    }
}

#[tauri::command]
pub fn shell_first_rows(epoch_ms: f64, navigation_ms: f64) {
    if markhor_contract::env_names::var_os(PROBE_ENV).is_some() {
        println!("first_rows_epoch_ms={epoch_ms:.1} navigation_epoch_ms={navigation_ms:.1}");
    }
}

#[tauri::command]
pub fn local_state(shell: State<'_, Shell>) -> Phase {
    shell.lock().phase.clone()
}

#[tauri::command]
pub fn local_retry(app: AppHandle) {
    tauri::async_runtime::spawn(connect(app));
}

#[tauri::command]
pub fn local_start(app: AppHandle, port: Option<u16>) {
    tauri::async_runtime::spawn(start_own(app, port));
}

/* the trusted local page; never a server page */
#[tauri::command]
pub async fn local_connect(
    app: AppHandle,
    address: String,
    name: Option<String>,
) -> Result<(), String> {
    connect_address(&app, &address, name.as_deref()).await
}

/* read-only row in the page's shortcut list */
#[tauri::command]
pub fn shell_global_shortcut(shell: State<'_, Shell>) -> Result<Option<String>, String> {
    settings::load(&shell.settings_path).map(|loaded| loaded.global_shortcut)
}
