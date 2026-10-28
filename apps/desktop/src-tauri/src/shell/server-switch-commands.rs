use tauri::{AppHandle, State, Webview};

use crate::server::list::Offer;
use crate::server::origin::origin_of;
use crate::shell::state::Shell;
use crate::shell::switch::{connect_address, offer_for};

/* only the connected server's own page may ask */
fn from_current_server(webview: &Webview, shell: &Shell) -> Result<(), String> {
    let page = webview
        .url()
        .ok()
        .and_then(|url| origin_of(url.as_str()).ok());

    match shell.server_origin() {
        Some(origin) if page.as_ref() == Some(&origin) => Ok(()),
        _ => Err("only the connected server's page can switch servers".to_owned()),
    }
}

#[tauri::command]
pub fn shell_server_offer(
    app: AppHandle,
    webview: Webview,
    shell: State<'_, Shell>,
    address: String,
) -> Result<Offer, String> {
    from_current_server(&webview, &shell)?;
    offer_for(&app, &address)
}

#[tauri::command]
pub async fn shell_switch_server(
    app: AppHandle,
    webview: Webview,
    shell: State<'_, Shell>,
    address: String,
    name: Option<String>,
) -> Result<(), String> {
    from_current_server(&webview, &shell)?;
    connect_address(&app, &address, name.as_deref(), true).await
}
