use tauri::{AppHandle, Manager, State, Webview};

use crate::platform::keychain;
use crate::server::choice::pair_candidate;
use crate::server::origin::origin_of;
use crate::shell::connect::{attach, connect};
use crate::shell::own::start_own;
use crate::shell::state::{Phase, Shell};
use crate::window::main::PROBE_ENV;

/* tokens only from the server's own page */
#[tauri::command]
pub fn shell_page_token(webview: Webview, shell: State<'_, Shell>, token: Option<String>) {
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

    shell.tracker.set(|input| {
        let unchanged = input.token == token && input.token_missing == token.is_none();

        if input.origin.as_deref() != Some(origin.as_str()) || unchanged {
            return false;
        }

        input.token_missing = token.is_none();
        input.token = token;
        true
    });
}

#[tauri::command]
pub fn shell_first_rows(epoch_ms: f64, navigation_ms: f64) {
    if std::env::var_os(PROBE_ENV).is_some() {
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

/* a pasted server address or pairing link */
#[tauri::command]
pub async fn local_connect(app: AppHandle, address: String) -> Result<(), String> {
    let client = app.state::<Shell>().client.clone();
    let (candidate, pair_url) = pair_candidate(&client, &address).await?;

    attach(&app, candidate, pair_url);
    Ok(())
}
