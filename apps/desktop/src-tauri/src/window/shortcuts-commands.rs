use std::path::PathBuf;

use tauri::{State, Webview};

use crate::platform::shortcuts_file::{self, SHORTCUTS_FILE};
use crate::shell::state::Shell;
use crate::speech::commands::from_server_page;

fn file_for(webview: &Webview, shell: &Shell) -> Result<PathBuf, String> {
    if !from_server_page(webview, shell) {
        return Err("shortcuts are saved only from Markhor's own page".to_owned());
    }

    Ok(shell.settings_path.with_file_name(SHORTCUTS_FILE))
}

#[tauri::command]
pub fn shell_shortcuts_read(
    webview: Webview,
    shell: State<'_, Shell>,
) -> Result<Option<String>, String> {
    shortcuts_file::read(&file_for(&webview, &shell)?)
}

#[tauri::command]
pub fn shell_shortcuts_write(
    webview: Webview,
    shell: State<'_, Shell>,
    text: Option<String>,
) -> Result<(), String> {
    shortcuts_file::write(&file_for(&webview, &shell)?, text.as_deref())
}

#[tauri::command]
pub fn shell_shortcuts_hydrate(
    webview: Webview,
    shell: State<'_, Shell>,
    local: Option<String>,
) -> Result<Option<String>, String> {
    shortcuts_file::hydrate(&file_for(&webview, &shell)?, local.as_deref())
}
