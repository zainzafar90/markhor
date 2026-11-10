use tauri::{AppHandle, State, Webview};

use crate::platform::keychain;
use crate::shell::state::Shell;
use crate::window::commands::{clean_token, follow_token, server_page_origin};

const NOT_SERVER_PAGE: &str = "Only the connected server's page can use its Keychain token.";

#[tauri::command]
pub fn shell_token_read(
    webview: Webview,
    shell: State<'_, Shell>,
) -> Result<Option<String>, String> {
    let origin = server_page_origin(&webview, &shell).ok_or(NOT_SERVER_PAGE)?;

    keychain::read(&origin).inspect_err(|error| log::warn!("{error}"))
}

/* null removes the item: sign-out */
#[tauri::command]
pub fn shell_token_save(
    app: AppHandle,
    webview: Webview,
    shell: State<'_, Shell>,
    token: Option<String>,
) -> Result<(), String> {
    let origin = server_page_origin(&webview, &shell).ok_or(NOT_SERVER_PAGE)?;
    let token = clean_token(token);
    let saved = match &token {
        Some(token) => keychain::store(&origin, token),
        None => keychain::remove(&origin),
    };

    saved.inspect_err(|error| log::warn!("{error}"))?;
    follow_token(&app, &shell, &origin, token);
    Ok(())
}
