use tauri::{AppHandle, State, Webview};

use crate::platform::keychain;
use crate::server::origin::origin_of;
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

/* separate Keychain account from the main token */
fn paired_account(url: &str) -> Result<String, String> {
    origin_of(url).map(|origin| format!("paired:{origin}"))
}

#[tauri::command]
pub fn shell_paired_token_read(
    webview: Webview,
    shell: State<'_, Shell>,
    url: String,
) -> Result<Option<String>, String> {
    server_page_origin(&webview, &shell).ok_or(NOT_SERVER_PAGE)?;

    keychain::read(&paired_account(&url)?).inspect_err(|error| log::warn!("{error}"))
}

/* keeps a token re-paired since */
fn remove_if_held(account: &str, expected: &str) -> Result<(), String> {
    match keychain::read(account)? {
        Some(current) if current == expected => keychain::remove(account),
        _ => Ok(()),
    }
}

/* null removes the item: unpair */
#[tauri::command]
pub fn shell_paired_token_save(
    webview: Webview,
    shell: State<'_, Shell>,
    url: String,
    token: Option<String>,
    expected: Option<String>,
) -> Result<(), String> {
    server_page_origin(&webview, &shell).ok_or(NOT_SERVER_PAGE)?;

    let account = paired_account(&url)?;
    let saved = match (clean_token(token), expected) {
        (Some(token), _) => keychain::store(&account, &token),
        (None, Some(expected)) => remove_if_held(&account, &expected),
        (None, None) => keychain::remove(&account),
    };

    saved.inspect_err(|error| log::warn!("{error}"))
}
